//! Golden-vector and negative regression tests for pure-Rust Sync V2 cryptography (`GV-055`, `GV-056`).

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use olaz::sync_v2_crypto::{
    calculate_agreement, compute_session_id, curve25519_verify, decrypt_message_cipher,
    decrypt_metadata_cipher, decrypt_metadata_cipher_with_sender, derive_chacha_aad_pair,
    encrypt_message_cipher, reseal_metadata_cipher_payload, split_sync_v2_frames,
    strip_curve_type_prefix, Sync2SessionRecord, SyncCurveKeyPair,
};

const GV055_SENDER_IK_PUB_HEX: &str =
    "05fd24ee78334b022be0b7975416303a90287876083e946a10e8c52de4a97a5244";
const GV055_RECEIVER_IK_PUB_HEX: &str =
    "05f79f8eec06523a2d2f36a7b21ed0b69e9a4a17c6e1c1494ccef333c83776a96d";
const GV055_RECEIVER_IK_PRIV_HEX: &str =
    "1046031a351a98df07a10748f8b290af1456f51e5fe2c976e54a23bf5ba17a42";
const GV055_RECEIVER_EK_PUB_HEX: &str =
    "05a5bfc64d7d7aef38378a7e2e94a838025fa45b79f48238bf10bfefa4d9205732";
const GV055_RECEIVER_EK_PRIV_HEX: &str =
    "f0edd5dbd22e2b974f28fedce80d82d70a74097aaee205ab528674b73ea55e5b";
const GV055_METADATA_CT_HEX: &str = "0a20d4ff4f2702ee6fdd2f3ec339217951a0888de8941b07898313be4d178b20238b127d31a615a2f31c9af1f1de20e5400c14bb28cd0b503144f8e528765826a4181e0a014ca78612b315c8845ece52a02910e01a7dc31457a2c285d2b032c3fc91a1b75b2033b5de7884e7f485db39f199be397937dd2700c0c7f0944255bf4256fa991fa88910b4679bf3a9144bb275479a1cf8eac29dedac8051ae230727b11a40620c5840e36513e7af7e8576ddc55a8609b6a3dbbbf92cf61907912e53c0cfb9b86ed3948e9085a0ddb4433c73b5bf62db5f6a966f2acea34f35c7fd06820702222105fd24ee78334b022be0b7975416303a90287876083e946a10e8c52de4a97a52442a355b194c4d46ecf34fe81fb0cbc15db21205a719ff6ad17472ae236457f928fdc47190afbbbd3f0cf7de944a292dc4f80025a0e705fb300138d2a1c4acf2ecd5ace201";
const GV055_MESSAGE_CT_HEX: &str = "6be0b83b3251992be1359a4d852b10c23a15110aa3928083f88abbb030364ec67cd8857836825d30d03eefe99ead923a2cb0db8881b340e32a3fa74ab792f1928a052a409ac852ca9a8726c55466bb16f0710ece0fadf3";
const GV055_SESSION_ID_B64: &str = "1P9PJwLub90vPsM5IXlRoIiN6JQbB4mDE75NF4sgI4s=";
const GV055_SESSION_RECORD_HEX: &str = "0a20d4ff4f2702ee6fdd2f3ec339217951a0888de8941b07898313be4d178b20238b122010747c32bc39758d341fc93d35a54da860d694cea67f086d7fdcf272845c2e5418d2a1c4acf2ecd5ace201";
const GV056_MSG_GL_FRAME_HEX: &str = "5400000028b52ffd04583d0200c4030801124a0a0c67726f75705f393030303031123a0a063110e9ef94d6b8321801200128e8320c353530313a1058696e206368616f2053796e63205632030038d25cee6f5b9a86a13811";

fn decode_hex(s: &str) -> Vec<u8> {
    assert_eq!(s.len() % 2, 0, "hex string must have even length");
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("valid hex byte"))
        .collect()
}

fn encode_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn decode_hex_32(s: &str) -> [u8; 32] {
    let bytes = decode_hex(s);
    bytes.try_into().expect("expected 32-byte hex")
}

fn decode_hex_33(s: &str) -> [u8; 33] {
    let bytes = decode_hex(s);
    bytes.try_into().expect("expected 33-byte hex")
}

fn gv055_keypairs() -> (Vec<u8>, SyncCurveKeyPair, SyncCurveKeyPair) {
    let sender_ik_pub = decode_hex(GV055_SENDER_IK_PUB_HEX);
    let receiver_ik =
        SyncCurveKeyPair::from_private_bytes(decode_hex_32(GV055_RECEIVER_IK_PRIV_HEX));
    let receiver_ek =
        SyncCurveKeyPair::from_private_bytes(decode_hex_32(GV055_RECEIVER_EK_PRIV_HEX));
    (sender_ik_pub, receiver_ik, receiver_ek)
}

fn write_varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(((v & 0x7F) | 0x80) as u8);
        v >>= 7;
    }
    out.push(v as u8);
}

fn read_varint(buf: &[u8], pos: &mut usize) -> u64 {
    let mut res = 0_u64;
    let mut shift = 0_u32;
    while *pos < buf.len() {
        let b = buf[*pos];
        *pos += 1;
        res |= u64::from(b & 0x7F) << shift;
        if (b & 0x80) == 0 {
            return res;
        }
        shift += 7;
    }
    panic!("truncated varint");
}

struct MetadataFields {
    session_id: Vec<u8>,
    ssk: Vec<u8>,
    signature: Vec<u8>,
    identity_key: Vec<u8>,
    encrypted_data: Vec<u8>,
    version: u64,
    session_aad: u64,
}

fn decode_metadata_fields(bytes: &[u8]) -> MetadataFields {
    let mut pos = 0;
    let mut f = MetadataFields {
        session_id: Vec::new(),
        ssk: Vec::new(),
        signature: Vec::new(),
        identity_key: Vec::new(),
        encrypted_data: Vec::new(),
        version: 0,
        session_aad: 0,
    };
    while pos < bytes.len() {
        let tag = read_varint(bytes, &mut pos);
        let field = tag >> 3;
        let wire = tag & 7;
        match (field, wire) {
            (1..=5, 2) => {
                let len = read_varint(bytes, &mut pos) as usize;
                let slice = bytes[pos..pos + len].to_vec();
                pos += len;
                match field {
                    1 => f.session_id = slice,
                    2 => f.ssk = slice,
                    3 => f.signature = slice,
                    4 => f.identity_key = slice,
                    5 => f.encrypted_data = slice,
                    _ => unreachable!(),
                }
            }
            (6, 0) => f.version = read_varint(bytes, &mut pos),
            (7, 0) => f.session_aad = read_varint(bytes, &mut pos),
            other => panic!("unexpected metadata field {other:?}"),
        }
    }
    f
}

fn encode_metadata_fields(f: &MetadataFields) -> Vec<u8> {
    let mut out = Vec::new();
    let push_bytes = |dst: &mut Vec<u8>, field: u64, data: &[u8]| {
        write_varint(dst, (field << 3) | 2);
        write_varint(dst, data.len() as u64);
        dst.extend_from_slice(data);
    };
    push_bytes(&mut out, 1, &f.session_id);
    push_bytes(&mut out, 2, &f.ssk);
    push_bytes(&mut out, 3, &f.signature);
    push_bytes(&mut out, 4, &f.identity_key);
    push_bytes(&mut out, 5, &f.encrypted_data);
    write_varint(&mut out, 6 << 3);
    write_varint(&mut out, f.version);
    write_varint(&mut out, 7 << 3);
    write_varint(&mut out, f.session_aad);
    out
}

#[test]
fn keypair_from_private_bytes_clamps_and_matches_gv055_public_keys() {
    let (_, receiver_ik, receiver_ek) = gv055_keypairs();
    // (INV-1) Curve25519 clamping + 0x05-prefixed Montgomery pubkey derivation matches libzproto_wasm.
    assert_eq!(
        receiver_ik.pub_key_33,
        decode_hex_33(GV055_RECEIVER_IK_PUB_HEX)
    );
    assert_eq!(
        receiver_ek.pub_key_33,
        decode_hex_33(GV055_RECEIVER_EK_PUB_HEX)
    );
    assert_eq!(receiver_ik.pub_key_33[0], 0x05);
    assert_eq!(receiver_ek.pub_key_33[0], 0x05);
    assert_eq!(receiver_ik.priv_key_32[0] & 0x07, 0);
    assert_eq!(receiver_ik.priv_key_32[31] & 0xC0, 0x40);

    let unclamped = [0xFF_u8; 32];
    let clamped = SyncCurveKeyPair::from_private_bytes(unclamped);
    // (INV-1) Unclamped private bytes are strictly clamped per X25519.
    assert_eq!(clamped.priv_key_32[0], 0xF8);
    assert_eq!(clamped.priv_key_32[31], 0x7F);
    assert_eq!(clamped.pub_key_33[0], 0x05);

    let from_parts =
        SyncCurveKeyPair::from_raw_parts(&receiver_ik.pub_key_33[1..33], &receiver_ik.priv_key_32)
            .expect("from_raw_parts accepts 32-byte raw pubkey");
    assert_eq!(from_parts, receiver_ik);

    let dbg = format!("{receiver_ik:?}");
    // (INV-2) Debug output must redact private key material.
    assert!(dbg.contains("[REDACTED]"));
    assert!(!dbg.contains(GV055_RECEIVER_IK_PRIV_HEX));
}

#[test]
fn derive_chacha_aad_pair_is_deterministic_and_distinct() {
    let (a1, a2) = derive_chacha_aad_pair(0);
    let (b1, b2) = derive_chacha_aad_pair(0);
    // (INV-1) PCG32 + ChaCha20 AAD derivation is deterministic for identical seeds.
    assert_eq!((a1, a2), (b1, b2));
    assert_ne!(a1, a2);
    assert_ne!(a1, [0_u8; 8]);
    assert_ne!(a2, [0_u8; 8]);

    let (c1, c2) = derive_chacha_aad_pair(1);
    // (INV-1) Distinct session_aad seeds produce distinct (aad1, aad2) pairs.
    assert_ne!((a1, a2), (c1, c2));
}

#[test]
fn gv055_metadata_message_cipher_and_session_proto_match_byte_for_byte() {
    let (sender_ik_pub, receiver_ik, receiver_ek) = gv055_keypairs();

    let sid = compute_session_id(
        &sender_ik_pub,
        &receiver_ik.pub_key_33,
        &receiver_ek.pub_key_33,
    )
    .expect("compute_session_id succeeds");
    // (INV-1) Session ID equals SHA256(sender_ik || receiver_ik || receiver_ek).
    assert_eq!(B64.encode(sid), GV055_SESSION_ID_B64);

    let metadata_ct = decode_hex(GV055_METADATA_CT_HEX);
    let (sess, meta_pt) = decrypt_metadata_cipher(&metadata_ct, &receiver_ik, &receiver_ek)
        .expect("GV-055 decrypt_metadata_cipher succeeds");
    // (INV-1) Decrypted SessionProto wire encoding and non-empty metadata plaintext match GV-055.
    assert_eq!(sess.session_id_base64(), GV055_SESSION_ID_B64);
    assert_eq!(encode_hex(&sess.encode_proto()), GV055_SESSION_RECORD_HEX);
    assert_eq!(meta_pt, b"ZALO_SYNC2_META_VECTOR_V1");

    let (sess_with_sender, meta_pt_2, sender_out) =
        decrypt_metadata_cipher_with_sender(&metadata_ct, &receiver_ik, &receiver_ek)
            .expect("decrypt_metadata_cipher_with_sender succeeds");
    assert_eq!(sess_with_sender, sess);
    assert_eq!(meta_pt_2, b"ZALO_SYNC2_META_VECTOR_V1");
    assert_eq!(sender_out, sender_ik_pub);

    // (INV-1) SessionProto encode/decode round-trip preserves all fields.
    let decoded = Sync2SessionRecord::decode_proto(&sess.encode_proto())
        .expect("SessionProto decode_proto succeeds");
    assert_eq!(decoded, sess);
    assert!(format!("{decoded:?}").contains("[REDACTED]"));

    let msg_ct = decode_hex(GV055_MESSAGE_CT_HEX);
    let msg_pt =
        decrypt_message_cipher(&msg_ct, &sess).expect("GV-055 decrypt_message_cipher succeeds");
    // (INV-1) MessageCipher decryption matches GV-055 plaintext byte-for-byte.
    assert_eq!(msg_pt, b"ZALO_SYNC2_MESSAGE_CHUNK_V1");

    let salt: [u8; 32] = msg_ct[0..32].try_into().expect("32-byte salt");
    let nonce: [u8; 12] = msg_ct[32..44].try_into().expect("12-byte nonce");
    let re_encrypted = encrypt_message_cipher(&msg_pt, &sess, &salt, &nonce)
        .expect("encrypt_message_cipher succeeds");
    // (INV-1) encrypt_message_cipher reproduces GV-055 ciphertext deterministically.
    assert_eq!(re_encrypted, msg_ct);

    let custom_pt = b"custom sync v2 message chunk payload";
    let custom_salt = [0x42_u8; 32];
    let custom_nonce = [0x24_u8; 12];
    let custom_ct = encrypt_message_cipher(custom_pt, &sess, &custom_salt, &custom_nonce)
        .expect("custom encrypt_message_cipher succeeds");
    let custom_dec =
        decrypt_message_cipher(&custom_ct, &sess).expect("custom decrypt_message_cipher succeeds");
    assert_eq!(custom_dec, custom_pt);

    let resealed = reseal_metadata_cipher_payload(
        &metadata_ct,
        &receiver_ik,
        &receiver_ek,
        b"EMBEDDED_BATCH2_NONEMPTY_PAYLOAD",
        &[0x11_u8; 12],
    )
    .expect("reseal_metadata_cipher_payload succeeds");
    let (resealed_sess, resealed_pt) =
        decrypt_metadata_cipher(&resealed, &receiver_ik, &receiver_ek)
            .expect("decrypt resealed metadata succeeds");
    // (INV-1) decrypt_metadata_cipher preserves non-empty embedded batchType==2 metadata plaintext.
    assert_eq!(resealed_sess, sess);
    assert_eq!(resealed_pt, b"EMBEDDED_BATCH2_NONEMPTY_PAYLOAD");
}

#[test]
fn decrypt_metadata_rejects_tampered_signature_tag_session_id_version_and_truncated_ssk() {
    let (_, receiver_ik, receiver_ek) = gv055_keypairs();
    let metadata_ct = decode_hex(GV055_METADATA_CT_HEX);

    // Tampered XEdDSA signature.
    let mut bad_sig = decode_metadata_fields(&metadata_ct);
    bad_sig.signature[0] ^= 0x01;
    let err = decrypt_metadata_cipher(
        &encode_metadata_fields(&bad_sig),
        &receiver_ik,
        &receiver_ek,
    )
    .expect_err("tampered XEdDSA signature must fail");
    // (INV-2) Tampered XEdDSA signature is rejected before key derivation.
    assert!(err.to_string().contains("XEdDSA"));

    // Direct curve25519_verify rejects bad length and tampered signature.
    assert!(curve25519_verify(&receiver_ik.pub_key_33, b"msg", &[0_u8; 63]).is_err());
    assert!(curve25519_verify(&receiver_ik.pub_key_33, b"msg", &[0_u8; 64]).is_err());

    // Tampered Poly1305 tag in MetadataProto.encrypted_data.
    let mut bad_data_tag = decode_metadata_fields(&metadata_ct);
    let last_idx = bad_data_tag.encrypted_data.len() - 1;
    bad_data_tag.encrypted_data[last_idx] ^= 0x80;
    let err = decrypt_metadata_cipher(
        &encode_metadata_fields(&bad_data_tag),
        &receiver_ik,
        &receiver_ek,
    )
    .expect_err("tampered encrypted_data Poly1305 tag must fail");
    // (INV-2) Tampered MetadataProto AEAD tag is rejected.
    assert!(err.to_string().contains("AEAD"));

    // Wrong session_id.
    let mut bad_sid = decode_metadata_fields(&metadata_ct);
    bad_sid.session_id[0] ^= 0xFF;
    let err = decrypt_metadata_cipher(
        &encode_metadata_fields(&bad_sid),
        &receiver_ik,
        &receiver_ek,
    )
    .expect_err("wrong session_id must fail");
    // (INV-2) Mismatched session_id is rejected in constant time.
    assert!(err.to_string().contains("session_id"));

    // Wrong receiver ephemeral key also fails session_id check.
    let wrong_ek = SyncCurveKeyPair::from_private_bytes([0x33_u8; 32]);
    assert!(decrypt_metadata_cipher(&metadata_ct, &receiver_ik, &wrong_ek).is_err());

    // Invalid MetadataProto.version.
    let mut bad_ver = decode_metadata_fields(&metadata_ct);
    bad_ver.version = 2;
    let err = decrypt_metadata_cipher(
        &encode_metadata_fields(&bad_ver),
        &receiver_ik,
        &receiver_ek,
    )
    .expect_err("unsupported version must fail");
    // (INV-2) Unsupported MetadataCipher version is rejected.
    assert!(err.to_string().contains("version"));

    // Invalid ssk[32] version byte.
    let mut bad_ssk_ver = decode_metadata_fields(&metadata_ct);
    bad_ssk_ver.ssk[32] = 0x02;
    let err = decrypt_metadata_cipher(
        &encode_metadata_fields(&bad_ssk_ver),
        &receiver_ik,
        &receiver_ek,
    )
    .expect_err("unsupported ssk version byte must fail");
    assert!(err.to_string().contains("ssk version"));

    // Truncated ssk (len != 125).
    let mut trunc_ssk = decode_metadata_fields(&metadata_ct);
    trunc_ssk.ssk.truncate(124);
    let err = decrypt_metadata_cipher(
        &encode_metadata_fields(&trunc_ssk),
        &receiver_ik,
        &receiver_ek,
    )
    .expect_err("truncated ssk must fail");
    // (INV-2) Truncated SSK length != 125 is rejected.
    assert!(err.to_string().contains("ssk length"));
}

#[test]
fn decrypt_message_cipher_rejects_tampered_tag_wrong_session_and_truncated_input() {
    let (_, receiver_ik, receiver_ek) = gv055_keypairs();
    let metadata_ct = decode_hex(GV055_METADATA_CT_HEX);
    let (sess, _) =
        decrypt_metadata_cipher(&metadata_ct, &receiver_ik, &receiver_ek).expect("valid metadata");
    let msg_ct = decode_hex(GV055_MESSAGE_CT_HEX);

    // Tampered Poly1305 tag.
    let mut bad_tag = msg_ct.clone();
    let last = bad_tag.len() - 1;
    bad_tag[last] ^= 0x01;
    // (INV-2) Tampered MessageCipher Poly1305 tag is rejected.
    assert!(decrypt_message_cipher(&bad_tag, &sess).is_err());

    // Wrong session_id in AAD.
    let mut wrong_sid_sess = sess.clone();
    wrong_sid_sess.session_id[0] ^= 0x01;
    // (INV-2) Wrong session_id fails MessageCipher AAD authentication.
    assert!(decrypt_message_cipher(&msg_ct, &wrong_sid_sess).is_err());

    // Truncated frame (< 60 bytes).
    assert!(decrypt_message_cipher(&msg_ct[..59], &sess).is_err());

    // SessionProto decode rejects missing fields.
    assert!(Sync2SessionRecord::decode_proto(&[]).is_err());

    // Curve key helpers validate key lengths & DH symmetry.
    assert!(strip_curve_type_prefix(&[0x05; 31]).is_err());
    let dh_ab =
        calculate_agreement(&receiver_ik.priv_key_32, &receiver_ek.pub_key_33).expect("DH(ik, ek)");
    let dh_ba =
        calculate_agreement(&receiver_ek.priv_key_32, &receiver_ik.pub_key_33).expect("DH(ek, ik)");
    // (INV-1) X25519 shared secret is commutative.
    assert_eq!(dh_ab, dh_ba);
}

#[test]
fn split_sync_v2_frames_parses_gv056_and_rejects_malformed_lengths() {
    let gv056_blob = decode_hex(GV056_MSG_GL_FRAME_HEX);
    let frames = split_sync_v2_frames(&gv056_blob).expect("GV-056 single frame splits cleanly");
    // (INV-1) GV-056 length-prefixed frame matches 0x54 (84) byte payload.
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0].len(), 0x54);
    assert_eq!(&frames[0][0..4], &[0x28, 0xB5, 0x2F, 0xFD]);

    // Multi-frame concatenation.
    let mut multi = Vec::new();
    multi.extend_from_slice(&3_u32.to_le_bytes());
    multi.extend_from_slice(b"abc");
    multi.extend_from_slice(&2_u32.to_le_bytes());
    multi.extend_from_slice(b"de");
    let multi_frames = split_sync_v2_frames(&multi).expect("multi-frame split succeeds");
    assert_eq!(multi_frames, vec![b"abc".as_slice(), b"de".as_slice()]);

    // Empty blob yields empty frame list.
    assert!(split_sync_v2_frames(&[]).expect("empty blob").is_empty());

    // (INV-2) Truncated header, zero-length frame, and overlong frame length are rejected.
    assert!(split_sync_v2_frames(&[0x01, 0x02, 0x03]).is_err());
    assert!(split_sync_v2_frames(&0_u32.to_le_bytes()).is_err());
    let mut overlong = Vec::new();
    overlong.extend_from_slice(&10_u32.to_le_bytes());
    overlong.extend_from_slice(b"short");
    assert!(split_sync_v2_frames(&overlong).is_err());
}

fn xeddsa_test_sign(signer: &SyncCurveKeyPair, message: &[u8]) -> [u8; 64] {
    use curve25519_dalek::{edwards::EdwardsPoint, montgomery::MontgomeryPoint, scalar::Scalar};
    use sha2::{Digest as _, Sha512};

    let mut priv_scalar = Scalar::from_bytes_mod_order(signer.priv_key_32);
    let mut a_point = EdwardsPoint::mul_base(&priv_scalar);
    if (a_point.compress().to_bytes()[31] >> 7) & 1 != 0 {
        priv_scalar = -priv_scalar;
        a_point = -a_point;
    }
    let pub_u: [u8; 32] = signer.pub_key_33[1..33].try_into().expect("32-byte u");
    assert_eq!(MontgomeryPoint(pub_u).to_edwards(0).unwrap(), a_point);
    let a_bytes = a_point.compress().to_bytes();

    let r_scalar = Scalar::from(123_456_789_u64);
    let r_bytes = EdwardsPoint::mul_base(&r_scalar).compress().to_bytes();

    let mut h_hasher = Sha512::new();
    h_hasher.update(r_bytes);
    h_hasher.update(a_bytes);
    h_hasher.update(message);
    let h_digest: [u8; 64] = h_hasher.finalize().into();
    let h_scalar = Scalar::from_bytes_mod_order_wide(&h_digest);
    let s_scalar = r_scalar + h_scalar * priv_scalar;

    let mut sig = [0_u8; 64];
    sig[0..32].copy_from_slice(&r_bytes);
    sig[32..64].copy_from_slice(&s_scalar.to_bytes());
    sig[63] &= 0x7f;
    sig
}

#[test]
fn rejects_small_order_keys_and_low_order_dh_in_agreement_xeddsa_and_metadata() {
    use olaz::sync_v2_crypto::compute_session_id;

    let sk = [0x42_u8; 32];
    let mut low_zero = [0_u8; 33];
    low_zero[0] = 0x05;
    let mut low_one = [0_u8; 33];
    low_one[0] = 0x05;
    low_one[1] = 0x01;

    let err_zero = calculate_agreement(&sk, &low_zero).expect_err("all-zero Montgomery pubkey must fail");
    assert!(err_zero.to_string().contains("low-order"));
    let err_one = calculate_agreement(&sk, &low_one).expect_err("order-4 Montgomery point 1 must fail");
    assert!(err_one.to_string().contains("low-order"));

    let msg = b"test_xeddsa_small_order_msg";
    let valid_sender = SyncCurveKeyPair::from_private_bytes([0x33_u8; 32]);
    let valid_sig = xeddsa_test_sign(&valid_sender, msg);
    curve25519_verify(&valid_sender.pub_key_33, msg, &valid_sig)
        .expect("control XEdDSA signature must verify");

    let a_small_err = curve25519_verify(&low_zero, msg, &valid_sig)
        .expect_err("small-order XEdDSA pubkey must be rejected");
    assert!(a_small_err.to_string().contains("small-order"));

    let mut small_r_sig = valid_sig;
    small_r_sig[0..32].copy_from_slice(&[
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ]);
    let r_small_err = curve25519_verify(&valid_sender.pub_key_33, msg, &small_r_sig)
        .expect_err("small-order R point in XEdDSA signature must be rejected");
    assert!(r_small_err.to_string().contains("small-order"));

    let (_, receiver_ik, receiver_ek) = gv055_keypairs();
    let mut fields = decode_metadata_fields(&decode_hex(GV055_METADATA_CT_HEX));
    fields.identity_key = valid_sender.pub_key_33.to_vec();
    fields.session_id = compute_session_id(
        &fields.identity_key,
        &receiver_ik.pub_key_33,
        &receiver_ek.pub_key_33,
    )
    .expect("session id")
    .to_vec();
    fields.ssk[33..65].fill(0);
    let mut signed_msg = Vec::with_capacity(2 + 8 + fields.ssk.len());
    signed_msg.extend_from_slice(&[0x06, 0x03]);
    signed_msg.extend_from_slice(&fields.session_aad.to_le_bytes());
    signed_msg.extend_from_slice(&fields.ssk);
    fields.signature = xeddsa_test_sign(&valid_sender, &signed_msg).to_vec();
    let crafted_low_ephem = encode_metadata_fields(&fields);
    let meta_err = decrypt_metadata_cipher_with_sender(&crafted_low_ephem, &receiver_ik, &receiver_ek)
        .expect_err("MetadataProto with low-order ephemeral pubkey must be rejected");
    assert!(
        meta_err.to_string().contains("low-order"),
        "expected low-order rejection after XEdDSA check, got: {meta_err}"
    );
}
