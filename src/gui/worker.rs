use super::*;

pub(super) static KNOWN_THREADS: std::sync::Mutex<(String, u64, Vec<(String, String, bool)>)> =
    std::sync::Mutex::new((String::new(), 0, Vec::new()));

pub(super) static VANISH_THREADS: std::sync::Mutex<(String, u64, Vec<String>)> =
    std::sync::Mutex::new((String::new(), 0, Vec::new()));


/// True when `s` belongs to the currently active account in `account_manager::active_uin()`.
pub(super) fn session_matches_active(s: &Session) -> bool {
    let uin = s.login.as_ref().map(|l| l.uin.as_str()).unwrap_or_default();
    !uin.is_empty() && uin == crate::account_manager::active_uin()
}

/// Run one friend-request mutation after re-checking that it applies to the
/// current server-side status; returns the fresh status afterwards.
async fn friend_request_action(
    s: &Session,
    action: crate::chat::FriendRequestAction,
    user_id: &str,
    msg: &str,
) -> anyhow::Result<crate::chat::FriendshipStatus> {
    use crate::chat::FriendRequestAction::*;
    let before = crate::chat::check_friendship_status(s, user_id).await?;
    if !action.allows(before) {
        anyhow::bail!("no {} friend request applies right now", action_label(action));
    }
    match action {
        Send => {
            crate::chat::send_friend_request(s, user_id, msg).await?;
        }
        Accept => {
            crate::chat::accept_friend_request(s, user_id).await?;
        }
        Reject => {
            crate::chat::reject_friend_request(s, user_id).await?;
        }
        Undo => {
            crate::chat::undo_friend_request(s, user_id).await?;
        }
    }
    Ok(crate::chat::check_friendship_status(s, user_id)
        .await
        .unwrap_or(crate::chat::FriendshipStatus::Unknown))
}

fn action_label(action: crate::chat::FriendRequestAction) -> &'static str {
    use crate::chat::FriendRequestAction::*;
    match action {
        Send => "send",
        Accept => "accept",
        Reject => "reject",
        Undo => "cancel",
    }
}

fn friend_request_done_message(action: crate::chat::FriendRequestAction) -> String {
    use crate::chat::FriendRequestAction::*;
    match action {
        Send => "Friend request sent".to_string(),
        Accept => "Friend request accepted".to_string(),
        Reject => "Friend request rejected".to_string(),
        Undo => "Friend request cancelled".to_string(),
    }
}

/// Download, decrypt, and import a single Sync V2 message batch (`batchType == 1`),
/// releasing `inflight` before emitting UI updates.
async fn process_sync_v2_msg_batch(
    s: &Session,
    uin: &str,
    sync_id: &str,
    url: &str,
    is_last: bool,
    gui_tx: &GuiTx,
    ctx: &WakeContext,
    inflight: Option<crate::history_sync::SyncV2InflightGuard>,
) {
    let note = "📥 Đang tải và giải mã gói tin nhắn từ điện thoại…".to_string();
    if session_matches_active(s) {
        let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
        ctx.request_repaint();
    }

    crate::logger::log_sync(&format!("batch msg về: sync={} last={}", sync_id, is_last));
    match crate::history_sync::import_sync_v2_messages_inner(s, url, Some(sync_id), is_last).await {
        Ok(count) => {
            let total = inflight.as_ref().map_or_else(
                || crate::history_sync::add_sync_v2_imported_count(count),
                |g| g.record_imported(count),
            );
            crate::logger::log_sync(&format!(
                "msg OK: sync={} count={} total={} last={}",
                sync_id, count, total, is_last
            ));
            if is_last {
                crate::history_sync::mark_sync_v2_last_seen();
            }
            drop(inflight);
            let fin = format!(
                "📥 Đã giải mã {total} tin nhắn (+{count} tin) từ điện thoại…"
            );
            if session_matches_active(s) {
                let epoch = crate::account_manager::account_epoch();
                let _ = gui_tx.send(GuiEvent::StatusUpdate(fin));
                let updated = load_hydrated_threads_for_account(uin, 50);
                if session_matches_activation(s, uin, epoch) {
                    let _ = gui_tx.send(GuiEvent::SyncThreadsUpdated {
                        account: uin.to_string(),
                        epoch,
                        threads: updated,
                    });
                }
            }
        }
        Err(e) => {
            let err_str = e.to_string();
            let err_lower = err_str.to_lowercase();
            let reason = if err_lower.contains("metadata")
                || err_lower.contains("session record")
                || err_lower.contains("khóa phiên")
            {
                crate::sync_state::SyncFailureReason::SessionRecordTimeout
            } else if err_lower.contains("http")
                || err_lower.contains("timeout")
                || err_lower.contains("tải")
                || err_lower.contains("connect")
                || err_lower.contains("dns")
            {
                crate::sync_state::SyncFailureReason::BatchTimeout
            } else {
                crate::sync_state::SyncFailureReason::CryptoError
            };
            let _ = crate::sync_state::SyncSessionRegistry::global().with_session_mut(
                sync_id,
                |st| {
                    st.record_batch_import_failure(reason);
                },
            );
            drop(inflight);
            crate::logger::log_sync(&format!("msg FAIL: sync={} err={}", sync_id, err_str));
            let err = format!("⚠️ Lỗi giải mã tin nhắn Sync v2 ({sync_id}): {err_str}");
            if session_matches_active(s) {
                let _ = gui_tx.send(GuiEvent::StatusUpdate(err));
            }
        }
    }
    ctx.request_repaint();
}

/// Route typed [`crate::chat::SyncControlEventV2`] control events into [`crate::sync_state::SyncSessionRegistry`],
/// process `batchType == 2` (`MetadataEmbedded`) before `batchType == 1` (`Message`),
/// and wire `BackupReady.checksum` for V1 fallback.
pub(super) async fn handle_mobile_sync_controls(
    mut events: Vec<crate::chat::SyncControlEventV2>,
    s: Session,
    gui_tx: GuiTx,
    ctx: WakeContext,
    trigger_sync_on_login: bool,
) {
    use crate::chat::SyncControlEventV2;
    use crate::sync_state::SyncSessionRegistry;

    if events.is_empty() || !session_matches_active(&s) {
        return;
    }
    let uin = s
        .login
        .as_ref()
        .map(|l| l.uin.as_str())
        .unwrap_or_default()
        .to_string();

    events.sort_by_key(|ev| match ev {
        SyncControlEventV2::SyncV2Batch {
            batch_type: 2,
            idx,
            ..
        } => (0u8, idx.unwrap_or(0)),
        SyncControlEventV2::SyncV2Batch {
            batch_type: 1,
            idx,
            ..
        } => (2u8, idx.unwrap_or(u32::MAX)),
        SyncControlEventV2::SyncV2EmptyDone { .. } => (3u8, u32::MAX),
        _ => (1u8, 0u32),
    });

    for sync_ev in events {
        if !session_matches_active(&s) {
            return;
        }
        let _batch_inflight_pre = matches!(
            sync_ev,
            SyncControlEventV2::SyncV2Batch {
                batch_type: 1 | 2,
                ..
            }
        )
        .then(crate::history_sync::SyncV2InflightGuard::enter);
        let (duplicate_v2_error, had_prior_502) = match &sync_ev {
            SyncControlEventV2::SyncV2Error {
                sync_id,
                idx,
                is_last,
                ..
            } if !sync_id.is_empty() => SyncSessionRegistry::global()
                .with_session(sync_id, |st| {
                    let dup = st.step().is_terminal()
                        || idx.is_some_and(|batch_idx| {
                            st.responsed_batch_ids().contains(&batch_idx)
                                && (!*is_last || st.total_batches().is_some())
                        });
                    let prior_502 = st.last_error_code() == Some(502);
                    (dup, prior_502)
                })
                .unwrap_or((false, false)),
            _ => (false, false),
        };
        let _ = SyncSessionRegistry::global().apply_control_event(&sync_ev);

        match sync_ev {
            SyncControlEventV2::TransferAfterLogin { temp_key } => {
                crate::history_sync::set_latest_mobile_temp_key(&temp_key);
                if trigger_sync_on_login {
                    let known = crate::chat::load_threads_cache_for(&uin);
                    if let Some(wtx) = WORKER_TX.get() {
                        let _ = wtx.send(WorkerCmd::SyncPhoneMessages {
                            threads: known,
                            send_phone_prompt: false,
                        });
                    }
                }
            }
            SyncControlEventV2::WaitingConfirmOnPhone { sync_id } => {
                if !sync_id.is_empty()
                    && crate::history_sync::active_v2_sync_id().as_deref()
                        != Some(sync_id.as_str())
                {
                    crate::logger::log_sync(&format!(
                        "bỏ qua WaitingConfirmOnPhone session cũ: sync={sync_id}"
                    ));
                    continue;
                }
                let note = "📲 Đang chờ bạn bấm 'Đồng bộ' trên màn hình Zalo điện thoại…".to_string();
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                    ctx.request_repaint();
                }
            }
            SyncControlEventV2::SyncV2MobileActive { sync_id } => {
                if !sync_id.is_empty()
                    && crate::history_sync::active_v2_sync_id().as_deref()
                        != Some(sync_id.as_str())
                {
                    continue;
                }
                crate::logger::log_sync(&format!("phone active (status=1): sync={sync_id}"));
                let note = "📱 Zalo trên điện thoại đã tiếp tục đồng bộ tin nhắn…".to_string();
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                    ctx.request_repaint();
                }
            }
            SyncControlEventV2::MobileBusyRestoring { sync_id } => {
                if let Some(ref sid) = sync_id {
                    let active = crate::history_sync::active_v2_sync_id();
                    if active.is_none() || (!sid.is_empty() && active.as_deref() != Some(sid.as_str())) {
                        continue;
                    }
                }
                let note = if trigger_sync_on_login {
                    "⚠️ Điện thoại đang bận sao lưu/khôi phục phiên trước — hãy mở Zalo trên điện thoại xác nhận hoặc thử lại sau ít phút".to_string()
                } else {
                    "⏳ Điện thoại đang nén và chuẩn bị dữ liệu tin nhắn…".to_string()
                };
                if sync_id.is_none()
                    && crate::history_sync::PHONE_SYNC_V1_REQUESTED
                        .load(std::sync::atomic::Ordering::Acquire)
                {
                    crate::history_sync::set_last_mobile_sync_status(Some(note.clone()));
                }
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                    ctx.request_repaint();
                }
            }
            SyncControlEventV2::UserConfirmed { sync_id, .. } => {
                if let Some(ref sid) = sync_id {
                    let active = crate::history_sync::active_v2_sync_id();
                    if active.is_none() || (!sid.is_empty() && active.as_deref() != Some(sid.as_str())) {
                        continue;
                    }
                }
                let note = "📲 Điện thoại đã xác nhận đồng bộ — đang nén và đóng gói tin nhắn…".to_string();
                if sync_id.is_none()
                    && crate::history_sync::PHONE_SYNC_V1_REQUESTED
                        .load(std::sync::atomic::Ordering::Acquire)
                {
                    crate::history_sync::set_last_mobile_sync_status(Some(note.clone()));
                }
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                    ctx.request_repaint();
                }
            }
            SyncControlEventV2::UserRejected { sync_id } => {
                if let Some(ref sid) = sync_id {
                    let active = crate::history_sync::active_v2_sync_id();
                    if active.is_none() || (!sid.is_empty() && active.as_deref() != Some(sid.as_str())) {
                        continue;
                    }
                }
                let note = "⚠️ Bạn đã từ chối yêu cầu đồng bộ tin nhắn trên điện thoại".to_string();
                if sync_id.is_none()
                    && crate::history_sync::PHONE_SYNC_V1_REQUESTED
                        .load(std::sync::atomic::Ordering::Acquire)
                {
                    crate::history_sync::set_last_mobile_sync_status(Some(note.clone()));
                }
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                    ctx.request_repaint();
                }
            }
            SyncControlEventV2::UserCancelled { sync_id } => {
                if let Some(ref sid) = sync_id {
                    let active = crate::history_sync::active_v2_sync_id();
                    if active.is_none() || (!sid.is_empty() && active.as_deref() != Some(sid.as_str())) {
                        continue;
                    }
                }
                let note = "Đã hủy đồng bộ tin nhắn trên điện thoại".to_string();
                if sync_id.is_none()
                    && crate::history_sync::PHONE_SYNC_V1_REQUESTED
                        .load(std::sync::atomic::Ordering::Acquire)
                {
                    crate::history_sync::set_last_mobile_sync_status(Some(note.clone()));
                }
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                    ctx.request_repaint();
                }
            }
            SyncControlEventV2::MobileLowStorage { sync_id } => {
                if (!sync_id.is_empty()
                    && crate::history_sync::active_v2_sync_id().as_deref()
                        != Some(sync_id.as_str()))
                    || (sync_id.is_empty()
                        && !crate::history_sync::PHONE_SYNC_RUNNING
                            .load(std::sync::atomic::Ordering::Relaxed))
                {
                    continue;
                }
                crate::logger::log_sync(&format!("mobile low storage (status=9): sync={sync_id}"));
                let note = "⚠️ Điện thoại không đủ dung lượng trống để đóng gói tin nhắn".to_string();
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                    ctx.request_repaint();
                }
            }
            SyncControlEventV2::MobileLogout { sync_id } => {
                if (!sync_id.is_empty()
                    && crate::history_sync::active_v2_sync_id().as_deref()
                        != Some(sync_id.as_str()))
                    || (sync_id.is_empty()
                        && !crate::history_sync::PHONE_SYNC_RUNNING
                            .load(std::sync::atomic::Ordering::Relaxed))
                {
                    continue;
                }
                crate::logger::log_sync(&format!("mobile logout (status=10): sync={sync_id}"));
                let note = "⚠️ Zalo trên điện thoại đã đăng xuất trong khi đồng bộ".to_string();
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                    ctx.request_repaint();
                }
            }
            SyncControlEventV2::BackupReady {
                url,
                file_name,
                encrypted_key,
                checksum,
            } => {
                if !crate::history_sync::mark_backup_url_seen(&url) {
                    crate::logger::log_sync(&format!("bỏ qua BackupReady trùng: {file_name}"));
                    continue;
                }
                let status_dl = format!("📥 Đang tải và giải mã gói đồng bộ tin nhắn ({file_name})…");
                crate::history_sync::set_last_mobile_sync_status(Some(status_dl.clone()));
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(status_dl));
                    ctx.request_repaint();
                }

                let v1_guard = crate::history_sync::SyncV2InflightGuard::enter();
                let checksum_opt = (!checksum.trim().is_empty()).then_some(checksum.as_str());
                match crate::history_sync::import_mobile_backup_container_with_checksum(
                    &s,
                    &url,
                    &encrypted_key,
                    checksum_opt,
                )
                .await
                {
                    Ok(count) => {
                        if v1_guard.is_current_run() {
                            let total = v1_guard.record_imported(count);
                            let note = format!("🎉 Đã giải mã & đồng bộ thành công {total} tin nhắn từ điện thoại vào ứng dụng!");
                            crate::history_sync::set_last_mobile_sync_status(Some(note.clone()));
                            if session_matches_active(&s) {
                                let epoch = crate::account_manager::account_epoch();
                                let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                                let updated = load_hydrated_threads_for_account(&uin, 50);
                                if session_matches_activation(&s, &uin, epoch) {
                                    let _ = gui_tx.send(GuiEvent::SyncThreadsUpdated {
                                        account: uin.clone(),
                                        epoch,
                                        threads: updated,
                                    });
                                }
                            }
                        }
                    }
                    Err(e) => {
                        if v1_guard.is_current_run() {
                            let err_note = format!("⚠️ Không thể giải mã gói đồng bộ ({file_name}): {e}");
                            crate::history_sync::set_last_mobile_sync_status(Some(err_note.clone()));
                            if session_matches_active(&s) {
                                let _ = gui_tx.send(GuiEvent::StatusUpdate(err_note));
                            }
                        }
                    }
                }
                ctx.request_repaint();
            }
            SyncControlEventV2::SyncV2Batch {
                url,
                sync_id,
                batch_type,
                idx: _,
                is_last,
            } => {
                if crate::history_sync::active_v2_sync_id().as_deref() != Some(sync_id.as_str()) {
                    if crate::history_sync::mark_stale_sync_v2_disposed(&sync_id) {
                        crate::logger::log_sync(&format!(
                            "bỏ qua + dọn 591 batch cũ: sync={} type={}",
                            sync_id, batch_type
                        ));
                        crate::socket::send_sync_ack_delete(
                            &sync_id,
                            crate::socket::SYNC_DISPOSE_OUTDATED,
                        );
                    }
                    continue;
                }

                if !crate::history_sync::mark_sync_v2_batch_seen(&sync_id, batch_type, &url) {
                    crate::logger::log_sync(&format!(
                        "bỏ qua batch trùng: sync={} type={}",
                        sync_id, batch_type
                    ));
                    continue;
                }

                let _ = SyncSessionRegistry::global()
                    .with_session_mut(&sync_id, |st| st.mark_batch_consumed(&url));

                if batch_type == 2 {
                    let inflight = crate::history_sync::SyncV2InflightGuard::enter();
                    let note = "📥 Đang giải mã thông tin phiên đồng bộ từ điện thoại…".to_string();
                    if session_matches_active(&s) {
                        let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                        ctx.request_repaint();
                    }
                    crate::logger::log_sync(&format!("batch meta về: sync={}", sync_id));
                    match crate::history_sync::import_sync_v2_meta_for_session(
                        &s,
                        Some(&sync_id),
                        &url,
                    )
                    .await
                    {
                        Ok((meta, embedded_imported)) => {
                            crate::history_sync::record_sync_v2_session(&sync_id, &meta.session_id);
                            if embedded_imported > 0 {
                                let total = inflight.record_imported(embedded_imported);
                                if session_matches_active(&s) {
                                    let epoch = crate::account_manager::account_epoch();
                                    let updated = load_hydrated_threads_for_account(&uin, 50);
                                    if session_matches_activation(&s, &uin, epoch) {
                                        let _ = gui_tx.send(GuiEvent::SyncThreadsUpdated {
                                            account: uin.clone(),
                                            epoch,
                                            threads: updated,
                                        });
                                        let _ = gui_tx.send(GuiEvent::StatusUpdate(format!(
                                            "📥 Đã giải mã {total} tin nhắn (+{embedded_imported} tin từ gói khóa phiên)…"
                                        )));
                                    }
                                }
                            } else if session_matches_active(&s) {
                                let _ = gui_tx.send(GuiEvent::StatusUpdate(
                                    "📲 Đã giải mã thông tin phiên từ điện thoại — đang chờ gói tin nhắn…".to_string(),
                                ));
                            }
                            if is_last {
                                crate::history_sync::mark_sync_v2_last_seen();
                            }
                            crate::logger::log_sync(&format!(
                                "meta OK: sync={} session={} embedded_msgs={}",
                                sync_id, meta.session_id, embedded_imported
                            ));
                            drop(inflight);
                        }
                        Err(e) => {
                            drop(inflight);
                            let _ = SyncSessionRegistry::global().with_session_mut(&sync_id, |st| {
                                st.fail_session_record(crate::sync_state::SyncFailureReason::CryptoError);
                            });
                            let err = format!("⚠️ Lỗi giải mã phiên Sync v2 ({sync_id}): {e}");
                            crate::logger::log_sync(&format!("meta FAIL: sync={} err={}", sync_id, e));
                            if session_matches_active(&s) {
                                let _ = gui_tx.send(GuiEvent::StatusUpdate(err));
                            }
                        }
                    }
                    ctx.request_repaint();
                } else if batch_type == 1 {
                    let inflight = crate::history_sync::SyncV2InflightGuard::enter();
                    let s_batch = s.clone();
                    let uin_batch = uin.clone();
                    let gui_tx_batch = gui_tx.clone();
                    let ctx_batch = ctx.clone();
                    tokio::spawn(async move {
                        process_sync_v2_msg_batch(
                            &s_batch,
                            &uin_batch,
                            &sync_id,
                            &url,
                            is_last,
                            &gui_tx_batch,
                            &ctx_batch,
                            Some(inflight),
                        )
                        .await;
                    });
                } else {
                    crate::logger::log_sync(&format!(
                        "batch unknown type: sync={} type={} last={}",
                        sync_id, batch_type, is_last
                    ));
                }
            }
            SyncControlEventV2::SyncV2EmptyDone { sync_id, .. } => {
                if !sync_id.is_empty()
                    && crate::history_sync::active_v2_sync_id().as_deref() != Some(sync_id.as_str())
                {
                    continue;
                }
                crate::logger::log_sync(&format!(
                    "sync v2 empty done (isLast=1, no url): sync={sync_id}"
                ));
                crate::history_sync::mark_sync_v2_last_seen();
                let fin = "🎉 Đã đồng bộ thành công (không có tin nhắn mới cần tải thêm từ điện thoại)!".to_string();
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(fin));
                    ctx.request_repaint();
                }
            }
            SyncControlEventV2::SyncV2MobileIdle { sync_id } => {
                if !sync_id.is_empty()
                    && crate::history_sync::active_v2_sync_id().as_deref() != Some(sync_id.as_str())
                {
                    continue;
                }
                if !sync_id.is_empty() {
                    let sid_wake = sync_id.clone();
                    let _ = SyncSessionRegistry::global()
                        .with_session_mut(&sid_wake, |st| st.mark_wakeup_sent());
                    tokio::spawn(async move {
                        let res = crate::socket::send_mobile_wakeup_and_wait(&sid_wake).await;
                        crate::logger::log_sync(&format!(
                            "phone idle (status=2): sync={sid_wake} wakeup_592_ok={}",
                            res.is_ok()
                        ));
                    });
                }
                let note = "📱 Zalo trên điện thoại đang tạm nghỉ (nền) — hãy giữ màn hình Zalo trên điện thoại mở để tiếp tục gửi tin nhắn…".to_string();
                if session_matches_active(&s) {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                    ctx.request_repaint();
                }
            }
            SyncControlEventV2::SyncV1Status {
                pc_name,
                public_key,
                status,
            } => {
                use crate::chat::MobileSyncV1Status;

                if !crate::history_sync::PHONE_SYNC_V1_REQUESTED
                    .load(std::sync::atomic::Ordering::Acquire)
                    || pc_name != s.computer_name
                    || crate::history_sync::get_sync_public_key().as_deref()
                        != Some(public_key.as_str())
                {
                    continue;
                }
                crate::logger::log_sync(&format!("V1 phone status: {status:?}"));
                if let MobileSyncV1Status::Failed(code) = status {
                    let note = format!("⚠️ Lỗi đồng bộ V1 từ điện thoại (mã {code})");
                    crate::history_sync::set_last_mobile_sync_status(Some(note.clone()));
                    if session_matches_active(&s) {
                        let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                        ctx.request_repaint();
                    }
                }
            }
            SyncControlEventV2::SyncV2Error {
                sync_id,
                idx,
                err,
                message,
                is_last,
            } => {
                if !sync_id.is_empty()
                    && crate::history_sync::active_v2_sync_id().as_deref() != Some(sync_id.as_str())
                {
                    if is_last || idx.is_none() || matches!(idx, Some(0 | 1)) {
                        crate::logger::log_sync(&format!(
                            "bỏ qua SyncV2Error session cũ: sync={sync_id} idx={idx:?} err={err} last={is_last}"
                        ));
                    }
                    continue;
                }
                if sync_id.is_empty()
                    && !crate::history_sync::PHONE_SYNC_RUNNING
                        .load(std::sync::atomic::Ordering::Relaxed)
                {
                    continue;
                }
                if duplicate_v2_error {
                    continue;
                }
                if err != 502 || !had_prior_502 || is_last {
                    crate::logger::log_sync(&format!(
                        "sync v2 error: sync={sync_id} idx={idx:?} err={err} last={is_last} msg={message}"
                    ));
                }
                let sync_running = crate::history_sync::PHONE_SYNC_RUNNING
                    .load(std::sync::atomic::Ordering::Relaxed);
                let total = crate::history_sync::sync_v2_imported_count();
                if let Some(note) = crate::history_sync::v2_error_status_note(
                    err,
                    is_last,
                    total,
                    sync_running,
                    had_prior_502,
                    &message,
                )
                .filter(|_| session_matches_active(&s))
                {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(note));
                    ctx.request_repaint();
                }
            }
        }
    }
}

pub enum WorkerCmd {
    RequestQr,
    LoginPassword {
        phone: String,
        pass: String,
    },
    RefreshThreads,
    RefreshThreadsManual,
    PollMessages {
        account_uin: String,
        epoch: u64,
        known_threads: Vec<(String, String, bool)>,
    },
    LoadGroupHistory {
        group_id: String,
        is_group: bool,
        /// Messages the GUI already holds. SQLite is read `have + 300` deep, so each
        /// "Tải thêm" reaches further back instead of re-reading the same newest 500.
        have: usize,
        /// `true` when triggered by an explicit user click ("Tải thêm" / "Đồng bộ"),
        /// `false` for background auto-hydration on thread open.
        user_initiated: bool,
    },
    /// Page group / Cloud history back from the server into SQLite: (id, name, is_group).
    SyncHistory {
        threads: Vec<(String, String, bool)>,
    },
    SendMessage {
        to_id: String,
        text: String,
        is_group: bool,
    },
    SendQuote {
        to_id: String,
        text: String,
        quoted: ChatMessage,
        is_group: bool,
    },
    React {
        to_id: String,
        is_group: bool,
        msg: ChatMessage,
        reaction: String,
    },
    DeleteForMe {
        to_id: String,
        is_group: bool,
        msg: ChatMessage,
    },
    /// Open a native picker and queue the chosen files in the composer.
    PickAttachments {
        mode: super::attachments::PickMode,
    },
    /// Upload and send queued files one after another. Still photos are moved together to
    /// the first photo's position (see `attachments::album_send_order`) so they form one
    /// album; everything else keeps its order. `caption` goes on the first photo, or, when
    /// the queue has no photo, is sent as a text message after the files.
    SendAttachments {
        to_id: String,
        is_group: bool,
        paths: Vec<std::path::PathBuf>,
        caption: String,
        original_hd: bool,
    },
    PlayVoice {
        url: String,
        file_name: String,
        msg_id: String,
    },
    OpenAttachmentFile {
        url: String,
        file_name: String,
        download_dir: String,
    },
    FetchStickerImage {
        key: String,
        url: String,
    },
    PersistThreads {
        uin: String,
        epoch: u64,
        threads: Vec<Thread>,
    },
    PinThread {
        thread_id: String,
        is_group: bool,
        pin: bool,
    },
    /// Look up a Zalo user by phone number (`chat::find_user_by_phone`).
    SearchByPhone {
        phone: String,
    },
    /// Look up a Zalo Official Account by OA id (`chat::find_oa_by_id`).
    SearchByOa {
        oa_id: String,
    },
    /// Re-check `/api/friend/reqstatus` for one user.
    CheckFriendship {
        user_id: String,
    },
    /// Fetch friend-request lists (incoming probe + outgoing) and batch-check
    /// `reqstatus` for the given existing-thread candidate ids (capped).
    LoadFriendRequests {
        candidate_ids: Vec<String>,
    },
    /// Send/accept/reject/undo a friend request. The worker re-checks the
    /// current status first and refuses an action that does not apply.
    FriendRequest {
        action: crate::chat::FriendRequestAction,
        user_id: String,
        msg: String,
    },
    MarkThreadUnread {
        thread_id: String,
        is_group: bool,
        unread: bool,
    },
    MuteThread {
        thread_id: String,
        is_group: bool,
        duration_sec: i64,
        mute: bool,
    },
    SyncPhoneMessages {
        threads: Vec<Thread>,
        send_phone_prompt: bool,
    },
    SendSeen {
        target: crate::chat::SeenReceiptTarget,
    },
}



static QR_COOLDOWN_UNTIL: std::sync::OnceLock<std::sync::Mutex<Option<std::time::Instant>>> =
    std::sync::OnceLock::new();

fn qr_cooldown_remaining_secs() -> Option<u64> {
    let lock = QR_COOLDOWN_UNTIL.get_or_init(|| std::sync::Mutex::new(None));
    let mut guard = lock.lock().ok()?;
    let until = (*guard)?;
    let now = std::time::Instant::now();
    if until > now {
        Some((until - now).as_secs().max(1))
    } else {
        *guard = None;
        None
    }
}

fn set_qr_cooldown(secs: u64) {
    let lock = QR_COOLDOWN_UNTIL.get_or_init(|| std::sync::Mutex::new(None));
    if let Ok(mut guard) = lock.lock() {
        *guard = Some(std::time::Instant::now() + std::time::Duration::from_secs(secs.max(1)));
    }
}

fn build_qr_color_image(q: &crate::qr::QrLogin) -> Option<RgbaImage> {
    if let Some(payload) = q.payload() {
        if let Ok(code) = qrcode::QrCode::new(payload.as_bytes()) {
            let w = code.width();
            let quiet_zone = 4;
            let total_w = w + quiet_zone * 2;
            let mut pixels = Vec::with_capacity(total_w * total_w * 4);
            for y in 0..total_w {
                for x in 0..total_w {
                    let in_qr = x >= quiet_zone
                        && x < quiet_zone + w
                        && y >= quiet_zone
                        && y < quiet_zone + w;
                    let dark = in_qr
                        && (code[(x - quiet_zone, y - quiet_zone)] == qrcode::Color::Dark);
                    let c = if dark {
                        [15, 23, 42, 255]
                    } else {
                        [255, 255, 255, 255]
                    };
                    pixels.extend_from_slice(&c);
                }
            }
            return Some(RgbaImage::from_rgba_unmultiplied(
                [total_w, total_w],
                &pixels,
            ));
        }
    }
    if let Some(b64_raw) = q.base64_png.as_deref() {
        use base64::{engine::general_purpose::STANDARD as B64, Engine};
        let b64 = b64_raw
            .trim()
            .strip_prefix("data:image/png;base64,")
            .unwrap_or(b64_raw.trim());
        if let Ok(bytes) = B64.decode(b64) {
            if let Ok(dyn_img) = image::load_from_memory(&bytes) {
                let rgba = dyn_img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                return Some(RgbaImage::from_rgba_unmultiplied(size, rgba.as_raw()));
            }
        }
    }
    None
}

pub(super) fn extract_msg_id(resp: &serde_json::Value) -> String {
    resp.get("data")
        .and_then(|d| d.get("msgId"))
        .and_then(|v| match v {
            serde_json::Value::String(s) => Some(s.clone()),
            serde_json::Value::Number(n) => Some(n.to_string()),
            _ => None,
        })
        .unwrap_or_default()
}

pub(super) fn resp_error_code(resp: &serde_json::Value) -> Option<i64> {
    resp.get("error_code")
        .and_then(|v| {
            v.as_i64()
                .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        })
        .filter(|c| *c != 0)
}

static MUTE_SYNC_EPOCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn bump_mute_sync_epoch() -> u64 {
    MUTE_SYNC_EPOCH.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
}

/// Fetch `/api/social/profile/getmute`, merge into `threads`, and emit `MuteSnapshotSynced`
/// only when `getmute` succeeds (`error_code == 0`) for the currently active account.
pub(super) async fn sync_mute_snapshot_for_session(
    s: &Session,
    threads: &mut [crate::chat::Thread],
    gui_tx: &GuiTx,
) {
    let activation_gen = crate::account_manager::account_epoch();
    let uin = s
        .login
        .as_ref()
        .map(|l| l.uin.clone())
        .unwrap_or_default();
    let mute_epoch = MUTE_SYNC_EPOCH.load(std::sync::atomic::Ordering::SeqCst);
    match crate::chat::get_mute_conversations(s).await {
        Ok(mute_resp) => {
            if let Some(code) = resp_error_code(&mute_resp) {
                crate::logger::log_error("gui::mute_sync", &format!("getmute error_code={code}"));
                return;
            }
            if MUTE_SYNC_EPOCH.load(std::sync::atomic::Ordering::SeqCst) != mute_epoch {
                return;
            }
            crate::unread::merge_mute_metadata(threads, &mute_resp);
            if session_matches_activation(s, &uin, activation_gen)
                && MUTE_SYNC_EPOCH.load(std::sync::atomic::Ordering::SeqCst) == mute_epoch
            {
                match crate::unread::extract_mute_map(&mute_resp, crate::login::unix_now()) {
                    Some(mute_map) => {
                        let _ = gui_tx.send(GuiEvent::MuteSnapshotSynced {
                            account: uin,
                            epoch: activation_gen,
                            mute_map,
                        });
                    }
                    None => {
                        crate::logger::log_error(
                            "gui::mute_sync",
                            "getmute response missing chatEntries/groupChatEntries",
                        );
                    }
                }
            }
        }
        Err(err) => {
            crate::logger::log_error("gui::mute_sync", &format!("getmute failed: {err}"));
        }
    }
}



static ARCHIVED_CHAT_VERSION: std::sync::atomic::AtomicI64 =
    std::sync::atomic::AtomicI64::new(0);
static ARCHIVED_STATUS_EPOCH: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static ARCHIVED_LIST_EPOCH: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
struct ArchivedResyncController {
    state: crate::chat::ArchivedResyncState,
    retry_abort: Option<tokio::task::AbortHandle>,
}

impl ArchivedResyncController {
    const fn new() -> Self {
        Self {
            state: crate::chat::ArchivedResyncState::new(),
            retry_abort: None,
        }
    }

    fn complete_external_snapshot(&mut self, activation_gen: u64, snapshot_version: i64) -> bool {
        let completed = self
            .state
            .complete_with_snapshot(activation_gen, snapshot_version, true);
        if completed {
            if let Some(handle) = self.retry_abort.take() {
                handle.abort();
            }
            self.state.cancel_active_retry(activation_gen);
        }
        completed
    }

    fn reset_for_activation(&mut self, activation_gen: u64) {
        if let Some(handle) = self.retry_abort.take() {
            handle.abort();
        }
        self.state.reset_for_activation(activation_gen);
    }
}

static ARCHIVED_RESYNC_CTRL: std::sync::Mutex<ArchivedResyncController> =
    std::sync::Mutex::new(ArchivedResyncController::new());

struct ArchivedStatusMutationCmd {
    uin: String,
    activation_gen: u64,
    enabled: bool,
    previous: bool,
    op_seq: u64,
}

struct ArchivedThreadMutationCmd {
    uin: String,
    activation_gen: u64,
    thread_id: String,
    is_group: bool,
    archive: bool,
    previous_archived: bool,
    version: i64,
    op_seq: u64,
}

fn reset_archived_chat_version() {
    ARCHIVED_STATUS_EPOCH.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    ARCHIVED_LIST_EPOCH.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if let Ok(mut ctrl) = ARCHIVED_RESYNC_CTRL.lock() {
        ARCHIVED_CHAT_VERSION.store(0, std::sync::atomic::Ordering::SeqCst);
        ctrl.reset_for_activation(crate::account_manager::account_epoch());
    } else {
        ARCHIVED_CHAT_VERSION.store(0, std::sync::atomic::Ordering::SeqCst);
    }
}

fn active_session_uin(s: &Session) -> String {
    s.login
        .as_ref()
        .map(|l| l.uin.clone())
        .unwrap_or_default()
}

fn session_matches_activation(s: &Session, expected_uin: &str, expected_gen: u64) -> bool {
    let session_uin = active_session_uin(s);
    session_uin == expected_uin
        && crate::chat::matches_account_activation(
            expected_uin,
            expected_gen,
            &crate::account_manager::active_uin(),
            crate::account_manager::account_epoch(),
        )
}

async fn sync_archived_chat_status_for_session(
    s: &Session,
    gui_tx: &GuiTx,
    ctx: &WakeContext,
) {
    let uin = active_session_uin(s);
    let activation_gen = crate::account_manager::account_epoch();
    if !session_matches_activation(s, &uin, activation_gen) {
        return;
    }
    let start_epoch = ARCHIVED_STATUS_EPOCH.load(std::sync::atomic::Ordering::SeqCst);
    let status_res = tokio::time::timeout(
        Duration::from_secs(15),
        crate::chat::get_archived_chat_status(s),
    )
    .await;
    match status_res {
        Ok(Ok(Some(enabled))) => {
            let current_epoch = ARCHIVED_STATUS_EPOCH.load(std::sync::atomic::Ordering::SeqCst);
            if session_matches_activation(s, &uin, activation_gen)
                && crate::chat::is_archived_status_epoch_current(start_epoch, current_epoch)
            {
                let _ = gui_tx.send(GuiEvent::ArchivedChatStatusSynced {
                    uin,
                    activation_gen,
                    enabled,
                });
                ctx.request_repaint();
            }
        }
        Ok(Ok(None)) => {}
        Ok(Err(e)) => {
            crate::logger::log_error("gui::archived_status_sync", &e.to_string());
        }
        Err(_) => {
            crate::logger::log_error("gui::archived_status_sync", "request timed out");
        }
    }
}

async fn sync_archived_chat_list_for_session(
    s: &Session,
    gui_tx: &GuiTx,
    ctx: &WakeContext,
) {
    let uin = active_session_uin(s);
    let activation_gen = crate::account_manager::account_epoch();
    if !session_matches_activation(s, &uin, activation_gen) {
        return;
    }
    let start_epoch = ARCHIVED_LIST_EPOCH.load(std::sync::atomic::Ordering::SeqCst);
    let res = tokio::time::timeout(
        Duration::from_secs(15),
        crate::chat::get_archived_chat_list(s, 0),
    )
    .await;
    match res {
        Ok(Ok(snap)) => {
            let has_items = snap.items.is_some();
            let should_emit = {
                let Ok(mut ctrl) = ARCHIVED_RESYNC_CTRL.lock() else {
                    return;
                };
                if !session_matches_activation(s, &uin, activation_gen)
                    || ARCHIVED_LIST_EPOCH.load(std::sync::atomic::Ordering::SeqCst) != start_epoch
                {
                    false
                } else {
                    let cur_ver = ARCHIVED_CHAT_VERSION.load(std::sync::atomic::Ordering::SeqCst);
                    let pending_ver = ctrl.state.pending_version(activation_gen);
                    if !crate::chat::should_emit_archived_list_sync(
                        cur_ver,
                        pending_ver,
                        snap.version,
                        has_items,
                    ) {
                        false
                    } else {
                        ARCHIVED_CHAT_VERSION.fetch_max(
                            snap.version.max(0),
                            std::sync::atomic::Ordering::SeqCst,
                        );
                        if has_items {
                            ctrl.complete_external_snapshot(activation_gen, snap.version);
                        }
                        true
                    }
                }
            };
            if !should_emit {
                return;
            }
            let _ = gui_tx.send(GuiEvent::ArchivedChatListSynced {
                uin,
                activation_gen,
                items: snap.items,
                version: snap.version,
            });
            ctx.request_repaint();
        }
        Ok(Err(e)) => {
            crate::logger::log_error("gui::archived_list_sync", &e.to_string());
        }
        Err(_) => {
            crate::logger::log_error("gui::archived_list_sync", "request timed out");
        }
    }
}

fn schedule_archived_resync_retry(
    s: &Session,
    uin: &str,
    activation_gen: u64,
    required_version: i64,
    gui_tx: &GuiTx,
    ctx: &WakeContext,
) {
    let retry_id = ARCHIVED_RESYNC_CTRL.lock().ok().and_then(|mut ctrl| {
        if !session_matches_activation(s, uin, activation_gen) {
            return None;
        }
        ctrl.state.mark_pending(required_version, activation_gen)
    });
    let Some(retry_id) = retry_id else {
        return;
    };
    let s_clone = s.clone();
    let uin_clone = uin.to_string();
    let gui_tx_clone = gui_tx.clone();
    let ctx_clone = ctx.clone();
    let handle = tokio::spawn(async move {
        let delays = [1u64, 2, 4, 8, 15];
        for delay_secs in delays {
            tokio::time::sleep(Duration::from_secs(delay_secs)).await;
            if !session_matches_activation(&s_clone, &uin_clone, activation_gen) {
                break;
            }
            let still_pending = ARCHIVED_RESYNC_CTRL
                .lock()
                .ok()
                .and_then(|ctrl| ctrl.state.pending_version(activation_gen))
                .is_some();
            if !still_pending {
                break;
            }
            let start_epoch = ARCHIVED_LIST_EPOCH.load(std::sync::atomic::Ordering::SeqCst);
            let res = tokio::time::timeout(
                Duration::from_secs(15),
                crate::chat::get_archived_chat_list(&s_clone, 0),
            )
            .await;
            if let Ok(Ok(snap)) = res {
                enum RetryOutcome {
                    Break,
                    Continue,
                    Emit {
                        items: Vec<crate::chat::ArchivedChatItem>,
                        snapshot_version: i64,
                        completed: bool,
                    },
                }
                let outcome = {
                    let Ok(mut ctrl) = ARCHIVED_RESYNC_CTRL.lock() else {
                        break;
                    };
                    if !session_matches_activation(&s_clone, &uin_clone, activation_gen) {
                        RetryOutcome::Break
                    } else if ARCHIVED_LIST_EPOCH.load(std::sync::atomic::Ordering::SeqCst)
                        != start_epoch
                    {
                        RetryOutcome::Continue
                    } else if let Some(cur_pending) = ctrl.state.pending_version(activation_gen) {
                        let min_ver = cur_pending.max(
                            ARCHIVED_CHAT_VERSION.load(std::sync::atomic::Ordering::SeqCst),
                        );
                        match crate::chat::evaluate_archived_resync_snapshot(min_ver, snap) {
                            crate::chat::ArchivedResyncEval::Apply {
                                items,
                                snapshot_version,
                            } => {
                                ARCHIVED_CHAT_VERSION.fetch_max(
                                    snapshot_version.max(0),
                                    std::sync::atomic::Ordering::SeqCst,
                                );
                                let completed = ctrl.state.complete_with_snapshot(
                                    activation_gen,
                                    snapshot_version,
                                    true,
                                );
                                RetryOutcome::Emit {
                                    items,
                                    snapshot_version,
                                    completed,
                                }
                            }
                            crate::chat::ArchivedResyncEval::StillPending => RetryOutcome::Continue,
                        }
                    } else {
                        RetryOutcome::Break
                    }
                };
                match outcome {
                    RetryOutcome::Break => break,
                    RetryOutcome::Continue => continue,
                    RetryOutcome::Emit {
                        items,
                        snapshot_version,
                        completed,
                    } => {
                        let _ = gui_tx_clone.send(GuiEvent::ArchivedChatListSynced {
                            uin: uin_clone.clone(),
                            activation_gen,
                            items: Some(items),
                            version: snapshot_version,
                        });
                        ctx_clone.request_repaint();
                        if completed {
                            break;
                        }
                    }
                }
            } else if !session_matches_activation(&s_clone, &uin_clone, activation_gen) {
                break;
            }
        }
        if let Ok(mut ctrl) = ARCHIVED_RESYNC_CTRL.lock() {
            if ctrl.state.finish_retry_loop(activation_gen, retry_id) {
                ctrl.retry_abort = None;
            }
        }
    });
    if let Ok(mut ctrl) = ARCHIVED_RESYNC_CTRL.lock() {
        if ctrl.state.active_retry_id(activation_gen) == Some(retry_id) {
            ctrl.retry_abort = Some(handle.abort_handle());
        } else {
            handle.abort();
        }
    }
}

fn spawn_archived_chat_sync_for_session(s: &Session, gui_tx: &GuiTx, ctx: &WakeContext) {
    let s_clone = s.clone();
    let gui_tx_clone = gui_tx.clone();
    let ctx_clone = ctx.clone();
    tokio::spawn(async move {
        tokio::join!(
            sync_archived_chat_status_for_session(&s_clone, &gui_tx_clone, &ctx_clone),
            sync_archived_chat_list_for_session(&s_clone, &gui_tx_clone, &ctx_clone),
        );
    });
}

fn dispatch_archived_control_events(
    archived_evs: Vec<crate::chat::ArchivedChatControlEvent>,
    status_evs: Vec<crate::chat::ArchivedChatStatusEvent>,
    s_snap: &Session,
    activation_gen: u64,
    gui_tx: &GuiTx,
    ctx: &WakeContext,
) {
    let uin = active_session_uin(s_snap);
    if !session_matches_activation(s_snap, &uin, activation_gen) {
        return;
    }
    let mut needs_list_sync = false;
    if let Some(last_status) = status_evs.last() {
        ARCHIVED_STATUS_EPOCH.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let _ = gui_tx.send(GuiEvent::ArchivedChatStatusSynced {
            uin,
            activation_gen,
            enabled: last_status.enabled,
        });
        ctx.request_repaint();
        if last_status.enabled {
            needs_list_sync = true;
        }
    }
    if !archived_evs.is_empty() {
        let max_ver = archived_evs.iter().map(|e| e.version).max().unwrap_or(0);
        let local_ver = ARCHIVED_CHAT_VERSION.load(std::sync::atomic::Ordering::SeqCst);
        let resync_pending = ARCHIVED_RESYNC_CTRL
            .lock()
            .ok()
            .and_then(|ctrl| ctrl.state.pending_version(activation_gen))
            .is_some();
        if max_ver > local_ver || local_ver == 0 || max_ver == 0 || resync_pending {
            needs_list_sync = true;
        }
    }
    if needs_list_sync {
        let s_clone = s_snap.clone();
        let gui_tx_clone = gui_tx.clone();
        let ctx_clone = ctx.clone();
        tokio::spawn(async move {
            sync_archived_chat_list_for_session(&s_clone, &gui_tx_clone, &ctx_clone).await;
        });
    }
}









#[cfg(windows)]
pub enum SettingsRequest {
    Save(String),
    Flush,
}

#[cfg(windows)]
static SETTINGS_TX: std::sync::OnceLock<std::sync::mpsc::Sender<SettingsRequest>> =
    std::sync::OnceLock::new();

#[cfg(windows)]
pub fn save_app_settings_with(
    slot: &std::sync::OnceLock<std::sync::mpsc::Sender<SettingsRequest>>,
    json: String,
    fallback_path: &std::path::Path,
) {
    let mut unsent_json = Some(json);
    if let Some(tx) = slot.get() {
        if let Some(payload) = unsent_json.take() {
            match tx.send(SettingsRequest::Save(payload)) {
                Ok(()) => return,
                Err(std::sync::mpsc::SendError(SettingsRequest::Save(returned))) => {
                    unsent_json = Some(returned);
                }
                Err(_) => {}
            }
        }
    }
    if let Some(payload) = unsent_json {
        if let Err(err) = crate::data_dir::write_private_atomic(fallback_path, payload.as_bytes()) {
            crate::logger::log_error("gui::save_app_settings", &err.to_string());
        }
    }
}

/// Queue a complete settings snapshot for ordered persistence on Windows.
#[cfg(windows)]
pub(super) fn save_app_settings(json: String) {
    save_app_settings_with(&SETTINGS_TX, json, std::path::Path::new("app_settings.json"));
}

#[cfg(windows)]
pub fn flush_app_settings_with(
    slot: &std::sync::OnceLock<std::sync::mpsc::Sender<SettingsRequest>>,
) -> bool {
    slot.get()
        .is_some_and(|tx| tx.send(SettingsRequest::Flush).is_ok())
}

/// Request an acknowledgment after the settings writer drains its queued saves.
#[cfg(windows)]
pub(super) fn flush_app_settings() -> bool {
    flush_app_settings_with(&SETTINGS_TX)
}

#[cfg(windows)]
pub fn write_app_settings(
    requests: std::sync::mpsc::Receiver<SettingsRequest>,
    gui_tx: GuiTx,
    path: &std::path::Path,
) {
    for request in requests {
        match request {
            SettingsRequest::Save(json) => {
                if crate::data_dir::write_private_atomic(path, json.as_bytes()).is_err() {
                    crate::logger::log_error("gui::save_app_settings", "Could not persist settings");
                    let _ = gui_tx.send(GuiEvent::SettingsSaveFailed);
                }
            }
            SettingsRequest::Flush => {
                let _ = gui_tx.send(GuiEvent::SettingsFlushed);
                break;
            }
        }
    }
}

#[cfg(windows)]
pub fn start_settings_writer_with(
    slot: &std::sync::OnceLock<std::sync::mpsc::Sender<SettingsRequest>>,
    gui_tx: &GuiTx,
    path: std::path::PathBuf,
) {
    if slot.get().is_some() {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let writer_tx = gui_tx.clone();
    match std::thread::Builder::new()
        .name("zalo-settings".into())
        .spawn(move || write_app_settings(rx, writer_tx, &path))
    {
        Ok(_) => {
            let _ = slot.set(tx);
        }
        Err(err) => {
            crate::logger::log_error("gui::start_settings_writer", &err.to_string());
            let _ = gui_tx.send(GuiEvent::SettingsSaveFailed);
        }
    }
}

/// Start the Windows settings writer once at GUI startup; subsequent calls are no-ops.
#[cfg(windows)]
pub(super) fn start_settings_writer(gui_tx: &GuiTx) {
    start_settings_writer_with(
        &SETTINGS_TX,
        gui_tx,
        std::path::PathBuf::from("app_settings.json"),
    );
}

fn load_available_gui_threads(uin: &str, cloud_id: &str, gui_tx: &GuiTx) -> Vec<Thread> {
    match crate::chat::load_gui_thread_summaries(uin, cloud_id) {
        Ok(threads) => threads,
        Err(_) => {
            let _ = gui_tx.send(GuiEvent::StatusUpdate(
                "Không đọc được bản lưu hội thoại. Đang dùng lịch sử SQLite.".to_string(),
            ));
            let mut threads = Vec::new();
            crate::chat::with_account_storage_lock(|| {
                let path = crate::store::db_path_for_account(uin);
                if let Ok(mut store) = crate::store::MessageStore::open(&path) {
                    if store.ensure_storage_owner(uin).is_ok() {
                        let _ = store.hydrate_gui_thread_summaries(&mut threads, cloud_id);
                    }
                }
            });
            threads
        }
    }
}

fn load_hydrated_threads_for_account(uin: &str, limit_per_thread: usize) -> Vec<Thread> {
    if !crate::account_manager::is_safe_uin(uin) {
        return Vec::new();
    }
    crate::chat::with_account_storage_lock(|| {
        let mut threads = crate::chat::load_threads_cache_for(uin);
        let path = crate::store::db_path_for_account(uin);
        if let Ok(mut store) = crate::store::MessageStore::open(&path) {
            if store.ensure_storage_owner(uin).is_ok() {
                let _ = store.hydrate_threads(&mut threads, limit_per_thread);
            }
        }
        threads
    })
}

pub(super) fn spawn_session_worker(session: Session, gui_tx: GuiTx, wake_ctx: WakeContext) {
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel::<WorkerCmd>();
    let _ = WORKER_TX.set(cmd_tx);
    #[cfg(windows)]
    start_settings_writer(&gui_tx);

    let session = std::sync::Arc::new(tokio::sync::Mutex::new(session));
    let poll_state =
        std::sync::Arc::new(tokio::sync::Mutex::new(crate::chat::PollState::default()));
    let _map_http_client = crate::location::build_map_http_client().ok();
    let _map_tile_sem = std::sync::Arc::new(tokio::sync::Semaphore::new(
        crate::media_resources::ACTIVE_JOBS,
    ));

    let gui_tx_spawn_err = gui_tx.clone();
    if let Err(err) = std::thread::Builder::new()
        .name("zalo-worker".into())
        .spawn(move || {
            let rt = match tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(err) => {
                    let _ = gui_tx.send(GuiEvent::StatusUpdate(format!(
                        "Không thể khởi tạo runtime nền: {err}"
                    )));
                    return;
                }
            };

            rt.block_on(async move {
                let (_archived_status_tx, archived_status_rx) =
                    tokio::sync::mpsc::unbounded_channel::<ArchivedStatusMutationCmd>();
                let (_archived_update_tx, archived_update_rx) =
                    tokio::sync::mpsc::unbounded_channel::<ArchivedThreadMutationCmd>();
                {
                    let session_status = session.clone();
                    let gui_tx_status = gui_tx.clone();
                    let ctx_status = wake_ctx.clone();
                    tokio::spawn(crate::chat::process_fifo_channel(
                        archived_status_rx,
                        move |cmd| {
                            let session_clone = session_status.clone();
                            let gui_tx_clone = gui_tx_status.clone();
                            let ctx_clone = ctx_status.clone();
                            async move {
                                let s = session_clone.lock().await.clone();
                                if !session_matches_activation(&s, &cmd.uin, cmd.activation_gen) {
                                    return;
                                }
                                let res = tokio::time::timeout(
                                    Duration::from_secs(20),
                                    crate::chat::update_archived_chat_status(&s, cmd.enabled),
                                )
                                .await
                                .unwrap_or_else(|_| Err(anyhow::anyhow!("hết thời gian chờ")));
                                if !session_matches_activation(&s, &cmd.uin, cmd.activation_gen) {
                                    return;
                                }
                                match res {
                                    Ok(()) => {
                                        ARCHIVED_STATUS_EPOCH
                                            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                        let _ = gui_tx_clone.send(
                                            GuiEvent::ArchivedChatStatusUpdated {
                                                uin: cmd.uin,
                                                activation_gen: cmd.activation_gen,
                                                enabled: cmd.enabled,
                                                previous: cmd.previous,
                                                op_seq: cmd.op_seq,
                                                error: None,
                                            },
                                        );
                                        ctx_clone.request_repaint();
                                        if cmd.enabled {
                                            tokio::spawn(async move {
                                                sync_archived_chat_list_for_session(
                                                    &s,
                                                    &gui_tx_clone,
                                                    &ctx_clone,
                                                )
                                                .await;
                                            });
                                        }
                                    }
                                    Err(err) => {
                                        crate::logger::log_error(
                                            "gui::archived_status_update",
                                            &err.to_string(),
                                        );
                                        let _ = gui_tx_clone.send(
                                            GuiEvent::ArchivedChatStatusUpdated {
                                                uin: cmd.uin,
                                                activation_gen: cmd.activation_gen,
                                                enabled: cmd.enabled,
                                                previous: cmd.previous,
                                                op_seq: cmd.op_seq,
                                                error: Some(err.to_string()),
                                            },
                                        );
                                        ctx_clone.request_repaint();
                                    }
                                }
                            }
                        },
                    ));
                }
                {
                    let session_upd = session.clone();
                    let gui_tx_upd = gui_tx.clone();
                    let ctx_upd = wake_ctx.clone();
                    tokio::spawn(crate::chat::process_fifo_channel(
                        archived_update_rx,
                        move |cmd| {
                            let session_clone = session_upd.clone();
                            let gui_tx_clone = gui_tx_upd.clone();
                            let ctx_clone = ctx_upd.clone();
                            async move {
                                let s = session_clone.lock().await.clone();
                                if !session_matches_activation(&s, &cmd.uin, cmd.activation_gen) {
                                    return;
                                }
                                let req_ver = ARCHIVED_CHAT_VERSION
                                    .load(std::sync::atomic::Ordering::SeqCst)
                                    .max(cmd.version);
                                let res = tokio::time::timeout(
                                    Duration::from_secs(20),
                                    crate::chat::update_archived_chat_list(
                                        &s,
                                        &cmd.thread_id,
                                        cmd.is_group,
                                        cmd.archive,
                                        req_ver,
                                    ),
                                )
                                .await
                                .unwrap_or_else(|_| Err(anyhow::anyhow!("hết thời gian chờ")));
                                if !session_matches_activation(&s, &cmd.uin, cmd.activation_gen) {
                                    return;
                                }
                                match res {
                                    Ok(upd) => {
                                        let ack_ver = upd.version.max(req_ver);
                                        {
                                            let Ok(mut ctrl) = ARCHIVED_RESYNC_CTRL.lock() else {
                                                return;
                                            };
                                            if !session_matches_activation(
                                                &s,
                                                &cmd.uin,
                                                cmd.activation_gen,
                                            ) {
                                                return;
                                            }
                                            if upd.need_sync {
                                                ctrl.state
                                                    .record_pending(ack_ver, cmd.activation_gen);
                                            }
                                            if ack_ver > 0 {
                                                ARCHIVED_CHAT_VERSION.fetch_max(
                                                    ack_ver,
                                                    std::sync::atomic::Ordering::SeqCst,
                                                );
                                            }
                                        }
                                        let mut synced_snapshot = None;
                                        let mut needs_retry = false;
                                        if upd.need_sync {
                                            let follow_res = tokio::time::timeout(
                                                Duration::from_secs(15),
                                                crate::chat::get_archived_chat_list(&s, 0),
                                            )
                                            .await;
                                            match follow_res {
                                                Ok(Ok(snap)) => {
                                                    let Ok(mut ctrl) = ARCHIVED_RESYNC_CTRL.lock()
                                                    else {
                                                        return;
                                                    };
                                                    if !session_matches_activation(
                                                        &s,
                                                        &cmd.uin,
                                                        cmd.activation_gen,
                                                    ) {
                                                        return;
                                                    }
                                                    if let Some(pending_ver) = ctrl
                                                        .state
                                                        .pending_version(cmd.activation_gen)
                                                    {
                                                        let min_ver = ack_ver.max(pending_ver).max(
                                                            ARCHIVED_CHAT_VERSION.load(
                                                                std::sync::atomic::Ordering::SeqCst,
                                                            ),
                                                        );
                                                        match crate::chat::evaluate_archived_resync_snapshot(
                                                            min_ver, snap,
                                                        ) {
                                                            crate::chat::ArchivedResyncEval::Apply {
                                                                items,
                                                                snapshot_version,
                                                            } => {
                                                                ARCHIVED_CHAT_VERSION.fetch_max(
                                                                    snapshot_version.max(0),
                                                                    std::sync::atomic::Ordering::SeqCst,
                                                                );
                                                                let completed = ctrl
                                                                    .complete_external_snapshot(
                                                                        cmd.activation_gen,
                                                                        snapshot_version,
                                                                    );
                                                                if !completed {
                                                                    needs_retry = true;
                                                                }
                                                                synced_snapshot = Some((
                                                                    items,
                                                                    snapshot_version,
                                                                ));
                                                            }
                                                            crate::chat::ArchivedResyncEval::StillPending => {
                                                                needs_retry = true;
                                                            }
                                                        }
                                                    }
                                                }
                                                Ok(Err(err)) => {
                                                    if !session_matches_activation(
                                                        &s,
                                                        &cmd.uin,
                                                        cmd.activation_gen,
                                                    ) {
                                                        return;
                                                    }
                                                    crate::logger::log_error(
                                                        "gui::archived_thread_resync",
                                                        &err.to_string(),
                                                    );
                                                    needs_retry = ARCHIVED_RESYNC_CTRL
                                                        .lock()
                                                        .ok()
                                                        .and_then(|ctrl| {
                                                            ctrl.state
                                                                .pending_version(cmd.activation_gen)
                                                        })
                                                        .is_some();
                                                }
                                                Err(_) => {
                                                    if !session_matches_activation(
                                                        &s,
                                                        &cmd.uin,
                                                        cmd.activation_gen,
                                                    ) {
                                                        return;
                                                    }
                                                    crate::logger::log_error(
                                                        "gui::archived_thread_resync",
                                                        "request timed out",
                                                    );
                                                    needs_retry = ARCHIVED_RESYNC_CTRL
                                                        .lock()
                                                        .ok()
                                                        .and_then(|ctrl| {
                                                            ctrl.state
                                                                .pending_version(cmd.activation_gen)
                                                        })
                                                        .is_some();
                                                }
                                            }
                                        }
                                        ARCHIVED_LIST_EPOCH
                                            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                        let _ = gui_tx_clone.send(
                                            GuiEvent::ArchivedThreadUpdated {
                                                uin: cmd.uin.clone(),
                                                activation_gen: cmd.activation_gen,
                                                thread_id: cmd.thread_id,
                                                is_group: cmd.is_group,
                                                archived: cmd.archive,
                                                previous_archived: cmd.previous_archived,
                                                op_seq: cmd.op_seq,
                                                version: ack_ver,
                                                synced_snapshot,
                                                error: None,
                                            },
                                        );
                                        ctx_clone.request_repaint();
                                        if needs_retry {
                                            schedule_archived_resync_retry(
                                                &s,
                                                &cmd.uin,
                                                cmd.activation_gen,
                                                ack_ver,
                                                &gui_tx_clone,
                                                &ctx_clone,
                                            );
                                        }
                                    }
                                    Err(err) => {
                                        crate::logger::log_error(
                                            "gui::archived_thread_update",
                                            &err.to_string(),
                                        );
                                        let _ = gui_tx_clone.send(
                                            GuiEvent::ArchivedThreadUpdated {
                                                uin: cmd.uin,
                                                activation_gen: cmd.activation_gen,
                                                thread_id: cmd.thread_id,
                                                is_group: cmd.is_group,
                                                archived: cmd.archive,
                                                previous_archived: cmd.previous_archived,
                                                op_seq: cmd.op_seq,
                                                version: req_ver,
                                                synced_snapshot: None,
                                                error: Some(err.to_string()),
                                            },
                                        );
                                        ctx_clone.request_repaint();
                                    }
                                }
                            }
                        },
                    ));
                }
                {
                    let s = session.lock().await.clone();
                    if let Some(li) = s.login.as_ref() {
                        if !li.uin.is_empty() {
                            crate::account_manager::set_active_uin(&li.uin);
                            let account = li.uin.clone();
                            let cloud_id = li.send2me_id.clone();
                            let epoch = crate::account_manager::account_epoch();
                            let gui_tx_startup = gui_tx.clone();
                            if let Ok(threads) = tokio::task::spawn_blocking(move || {
                                load_available_gui_threads(&account, &cloud_id, &gui_tx_startup)
                            })
                            .await
                            {
                                let _ = gui_tx.send(GuiEvent::StartupThreadsLoaded {
                                    account: li.uin.clone(),
                                    epoch,
                                    threads,
                                });
                                wake_ctx.request_repaint();
                            }
                        }
                    }
                    let _ = crate::login::get_server_info(&s).await;
                }
                // Message poll timer (HTTP `lp_chat` fallback). Match Zalo PC native behavior:
                // when the real-time `zpw_ws` WebSocket is connected & authenticated, let WS
                // carry live/offline pushes instead of hammering HTTP `lp_chat` every 1.2 s.
                tokio::spawn(async {
                    let mut tick = tokio::time::interval(Duration::from_millis(1200));
                    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                    loop {
                        tick.tick().await;
                        if crate::socket::is_connected() {
                            continue;
                        }
                        let known_entry = KNOWN_THREADS.lock().map(|k| k.clone()).ok();
                        if let Some((account_uin, epoch, known_threads)) = known_entry {
                            if crate::account_manager::is_safe_uin(&account_uin)
                                && account_uin == crate::account_manager::active_uin()
                                && epoch == crate::account_manager::account_epoch()
                            {
                                if let Some(tx) = WORKER_TX.get() {
                                    let _ = tx.send(WorkerCmd::PollMessages {
                                        account_uin,
                                        epoch,
                                        known_threads,
                                    });
                                }
                            }
                        }
                    }
                });

                // Friend-request poll: every 60 s ask for the incoming/outgoing
                // lists plus reqstatus for known 1-1 threads, so a new incoming
                // request surfaces without opening the palette folder first.
                tokio::spawn(async {
                    let mut tick = tokio::time::interval(Duration::from_secs(60));
                    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                    loop {
                        tick.tick().await;
                        let known_entry = KNOWN_THREADS.lock().map(|k| k.clone()).ok();
                        let Some((account_uin, epoch, known_threads)) = known_entry else {
                            continue;
                        };
                        if !crate::account_manager::is_safe_uin(&account_uin)
                            || account_uin != crate::account_manager::active_uin()
                            || epoch != crate::account_manager::account_epoch()
                        {
                            continue;
                        }
                        let candidate_ids: Vec<String> = known_threads
                            .into_iter()
                            .filter(|(_, _, is_group)| !*is_group)
                            .map(|(id, _, _)| id)
                            .collect();
                        if let Some(tx) = WORKER_TX.get() {
                            let _ = tx.send(WorkerCmd::LoadFriendRequests { candidate_ids });
                        }
                    }
                });

                // Scheduled messages worker (#38) + optional HTTP REST API server (#35)
                {
                    // Vanish sweep (tin nhắn tự xoá local-only): nhịp tick 2s riêng.
                    // RẺ: early-return ngay khi `VANISH_THREADS` rỗng (cache memory, không
                    // query DB mỗi tick). Chỉ thread có vanish mới đọc SQLite + gửi event.
                    let gui_tx_vanish = gui_tx.clone();
                    let ctx_vanish = wake_ctx.clone();
                    tokio::spawn(async move {
                        let mut tick = tokio::time::interval(Duration::from_secs(2));
                        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                        let mut db_compact_ticks: u32 = 0;
                        loop {
                            tick.tick().await;
                            let cur_uin = crate::account_manager::active_uin();
                            let cur_epoch = crate::account_manager::account_epoch();
                            if cur_uin.is_empty() {
                                continue;
                            }
                            db_compact_ticks = db_compact_ticks.wrapping_add(1);
                            if db_compact_ticks % 900 == 0 {
                                let compact_db = crate::store::db_path_for_account(&cur_uin);
                                let _ = tokio::task::spawn_blocking(move || {
                                    crate::chat::with_account_storage_lock(|| {
                                        if let Ok(store) =
                                            crate::store::MessageStore::open(&compact_db)
                                        {
                                            let _ = store.maintenance_compact();
                                        }
                                    });
                                })
                                .await;
                            }
                            let watch: Vec<String> = VANISH_THREADS
                                .lock()
                                .ok()
                                .filter(|v| v.0 == cur_uin && v.1 == cur_epoch)
                                .map(|v| v.2.clone())
                                .unwrap_or_default();
                            if watch.is_empty() {
                                continue;
                            }
                            let db_path = crate::store::db_path_for_account(&cur_uin);
                            let sweep_uin = cur_uin.clone();
                            let now_ms = crate::login::unix_now().saturating_mul(1000);
                            let swept: Vec<(String, Vec<String>)> =
                                tokio::task::spawn_blocking(move || {
                                    crate::chat::with_account_storage_lock(|| {
                                        let mut out = Vec::new();
                                        let Ok(mut store) =
                                            crate::store::MessageStore::open(&db_path)
                                        else {
                                            return out;
                                        };
                                        if store.ensure_storage_owner(&sweep_uin).is_err() {
                                            return out;
                                        }
                                        for tid in watch {
                                            let Ok(msgs) = store.messages_for(&tid, 500) else {
                                                continue;
                                            };
                                            if msgs.is_empty() {
                                                continue;
                                            }
                                            let Some((dur, start)) =
                                                store.load_thread_vanish(&tid)
                                            else {
                                                continue;
                                            };
                                            let setting = crate::chat::VanishSetting {
                                                duration_sec: dur,
                                                started_at_sec: start,
                                            };
                                            let dur_ms = dur.saturating_mul(1000);
                                            let start_ms = start.saturating_mul(1000);
                                            let mut expired_ids = Vec::new();
                                            for sm in msgs {
                                                if sm.text.trim()
                                                    == crate::chat::VANISH_EXPIRED_TEXT
                                                    || sm.raw_json.trim()
                                                        == crate::store::VANISH_TOMBSTONE_JSON
                                                {
                                                    continue;
                                                }
                                                let ts =
                                                    crate::clock::normalize_ts_ms(sm.ts);
                                                if ts < start_ms {
                                                    continue;
                                                }
                                                if now_ms.saturating_sub(ts) >= dur_ms
                                                    && setting.is_expired(ts, now_ms)
                                                {
                                                    expired_ids.push(sm.msg_id.clone());
                                                }
                                            }
                                            if !expired_ids.is_empty() {
                                                out.push((tid, expired_ids));
                                            }
                                        }
                                        out
                                    })
                                })
                                .await
                                .unwrap_or_default();
                            if swept.is_empty()
                                || crate::account_manager::active_uin() != cur_uin
                                || crate::account_manager::account_epoch() != cur_epoch
                            {
                                continue;
                            }
                            for (tid, ids) in swept {
                                let _ = gui_tx_vanish.send(GuiEvent::VanishExpired {
                                    thread_id: tid,
                                    expired_ids: ids,
                                });
                            }
                            ctx_vanish.request_repaint();
                        }
                    });
                }
                {
                    // Reminder tick (WaveA1): ké nhịp 2s của vanish sweep — claim
                    // message_reminders tới hạn qua mọi DB acc rồi bắn ReminderDue 1 lần.
                    // Không early-return theo VANISH_THREADS (reminder độc lập vanish).
                    let gui_tx_rem = gui_tx.clone();
                    let ctx_rem = wake_ctx.clone();
                    tokio::spawn(async move {
                        let mut tick = tokio::time::interval(Duration::from_secs(2));
                        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                        loop {
                            tick.tick().await;
                            let cur_uin = crate::account_manager::active_uin();
                            if cur_uin.is_empty() {
                                continue;
                            }
                            let now_sec = crate::login::unix_now() as i64;
                            let due: Vec<crate::store::ReminderItem> =
                                tokio::task::spawn_blocking(move || {
                                    let mut out = Vec::new();
                                    let db = crate::store::db_path_for_account(&cur_uin);
                                    if let Ok(mut store) = crate::store::MessageStore::open(&db) {
                                        out.extend(store.claim_due_reminders(now_sec));
                                    }
                                    out.sort_by_key(|r| r.due_at);
                                    out
                                })
                                .await
                                .unwrap_or_default();
                            if due.is_empty() {
                                continue;
                            }
                            let _ = gui_tx_rem.send(GuiEvent::ReminderDue(due));
                            ctx_rem.request_repaint();
                        }
                    });
                }
                {
                    let s_kw = session.clone();
                    let gui_tx_kw = gui_tx.clone();
                    let ctx_kw = wake_ctx.clone();
                    tokio::spawn(async move {
                        let s = s_kw.lock().await.clone();
                        if s.login.is_some() {
                            if let Some(tx) = WORKER_TX.get() {
                                let _ = tx.send(WorkerCmd::RefreshThreads);
                            }
                            if let Ok(kws) = crate::chat::fetch_sticker_suggest_keywords(&s).await {
                                if !kws.is_empty() {
                                    let _ = gui_tx_kw
                                        .send(GuiEvent::StickerSuggestKeywordsLoaded(kws));
                                    ctx_kw.request_repaint();
                                }
                            }
                        }
                    });
                }


                // 1) Real-time `zpw_ws` WebSocket loop for instant chat messages + VoIP events
                {
                    let s_ws = session.clone();
                    let gui_tx_ws = gui_tx.clone();
                    let ctx_ws = wake_ctx.clone();
                    tokio::spawn(async move {
                        let mut ws_rx: Option<
                            tokio::sync::mpsc::UnboundedReceiver<crate::socket::WsEvent>,
                        > = None;
                        let mut ws_sek = String::new();
                        let mut ws_uin = String::new();
                        loop {
                            let s_snap = s_ws.lock().await.clone();
                            if s_snap.login.is_some() {
                                let cur_sek = s_snap.zpw_sek.clone().unwrap_or_default();
                                let cur_uin = s_snap
                                    .login
                                    .as_ref()
                                    .map(|l| l.uin.as_str())
                                    .unwrap_or_default()
                                    .to_string();
                                if !cur_sek.is_empty()
                                    && (ws_rx.is_none() || ws_sek != cur_sek || ws_uin != cur_uin)
                                {
                                    ws_sek = cur_sek;
                                    ws_uin = cur_uin;
                                    ws_rx = Some(crate::socket::spawn(s_snap.clone()));
                                }
                                if let Some(rx) = ws_rx.as_mut() {
                                    let ws_gen = crate::account_manager::account_epoch();
                                    match tokio::time::timeout(
                                        Duration::from_millis(1500),
                                        rx.recv(),
                                    )
                                    .await
                                    {
                                        Ok(Some(ev)) => {
                                            if !session_matches_activation(&s_snap, &ws_uin, ws_gen) {
                                                continue;
                                            }
                                            crate::reactions::trace_ws_payload(
                                                ev.cmd,
                                                ev.sub_cmd,
                                                &ev.payload,
                                            );
                                            let data_node = ev
                                                .payload
                                                .get("data")
                                                .unwrap_or(&ev.payload);
                                            crate::chat::dispatch_file_done_controls(data_node);
                                            let mute_evs = crate::chat::extract_mute_controls(
                                                data_node,
                                                crate::login::unix_now() as i64,
                                            );
                                            if !mute_evs.is_empty()
                                                && session_matches_activation(
                                                    &s_snap, &ws_uin, ws_gen,
                                                )
                                            {
                                                bump_mute_sync_epoch();
                                                let _ = gui_tx_ws.send(
                                                    GuiEvent::MuteEventsReceived {
                                                        account: ws_uin.clone(),
                                                        epoch: ws_gen,
                                                        events: mute_evs,
                                                    },
                                                );
                                                ctx_ws.request_repaint();
                                            }
                                            let (typing_evs, mut seen_evs) =
                                                crate::chat::extract_typing_and_seen_controls(data_node);
                                            let status_seen_evs = crate::chat::extract_status_seen_events(
                                                data_node,
                                                ev.cmd == crate::socket::CMD_PUSH_STATUS_GROUP,
                                            );
                                            if !status_seen_evs.is_empty() {
                                                seen_evs.extend(status_seen_evs);
                                            }
                                            if !typing_evs.is_empty() {
                                                let _ = gui_tx_ws.send(GuiEvent::TypingEventsReceived(typing_evs));
                                                ctx_ws.request_repaint();
                                            }
                                            if !seen_evs.is_empty() {
                                                let _ = gui_tx_ws.send(GuiEvent::SeenEventsReceived(seen_evs));
                                                ctx_ws.request_repaint();
                                            }
                                            let clear_unreads = crate::unread::extract_clear_unreads_with_default(
                                                data_node,
                                                ev.cmd == crate::socket::CMD_CLEAR_UNREADS_GROUP,
                                            );
                                            if !clear_unreads.is_empty()
                                                && session_matches_activation(&s_snap, &ws_uin, ws_gen)
                                            {
                                                let db_uin = ws_uin.clone();
                                                let db_points = clear_unreads.clone();
                                                tokio::task::spawn_blocking(move || {
                                                    let db = crate::store::db_path_for_account(&db_uin);
                                                    if let Ok(mut store) = crate::store::MessageStore::open(&db) {
                                                        for pt in &db_points {
                                                            let _ = store.set_thread_read(
                                                                &pt.thread_id,
                                                                &pt.last_msg_id,
                                                            );
                                                        }
                                                    }
                                                });
                                                let _ = gui_tx_ws.send(GuiEvent::ReadPointsSynced {
                                                    account: ws_uin.clone(),
                                                    epoch: ws_gen,
                                                    points: clear_unreads,
                                                });
                                                ctx_ws.request_repaint();
                                            }
                                            let react_evs =
                                                crate::reactions::parse_reaction_events(data_node);
                                            if !react_evs.is_empty() {
                                                let _ = gui_tx_ws
                                                    .send(GuiEvent::ReactionEventsReceived(react_evs));
                                                ctx_ws.request_repaint();
                                            }
                                            let archived_evs =
                                                crate::chat::extract_archived_chat_controls(data_node);
                                            let archived_status_evs =
                                                crate::chat::extract_archived_chat_status_controls(
                                                    data_node,
                                                );
                                            if !archived_evs.is_empty()
                                                || !archived_status_evs.is_empty()
                                            {
                                                dispatch_archived_control_events(
                                                    archived_evs,
                                                    archived_status_evs,
                                                    &s_snap,
                                                    ws_gen,
                                                    &gui_tx_ws,
                                                    &ctx_ws,
                                                );
                                            }

                                            let sync_evs =
                                                crate::chat::extract_sync_control_events_v2(data_node);
                                            if !sync_evs.is_empty() {
                                                let s_sync = s_snap.clone();
                                                let gui_tx_sync = gui_tx_ws.clone();
                                                let ctx_sync = ctx_ws.clone();
                                                tokio::spawn(async move {
                                                    handle_mobile_sync_controls(
                                                        sync_evs,
                                                        s_sync,
                                                        gui_tx_sync,
                                                        ctx_sync,
                                                        true,
                                                    )
                                                    .await;
                                                });
                                            }
                                            if ev.is_chat_ish() {
                                                let mut ws_threads = Vec::new();
                                                if let Some(li) = s_snap.login.as_ref() {
                                                    if !li.send2me_id.is_empty() {
                                                        ws_threads.push(Thread {
                                                            presentation: Default::default(),
                                                            unread: Default::default(),
                                                            id: li.send2me_id.clone(),
                                                            name: "Cloud của tôi (Lưu trữ)"
                                                                .into(),
                                                            preview: String::new(),
                                                            time: String::new(),
                                                            avatar: None,
                                                            is_group: false,
                                                            messages: Vec::new(),
                                                            vanish: None,
                                                        });
                                                    }
                                                }
                                                if let Ok(known) = KNOWN_THREADS.lock() {
                                                    if known.0 == ws_uin && known.1 == ws_gen {
                                                        for (id, name, is_group) in known.2.iter() {
                                                            if !ws_threads.iter().any(|t| &t.id == id) {
                                                                ws_threads.push(Thread {
                                                                    presentation: Default::default(),
                                                                    unread: Default::default(),
                                                                    id: id.clone(),
                                                                    name: name.clone(),
                                                                    preview: String::new(),
                                                                    time: String::new(),
                                                                    avatar: None,
                                                                    is_group: *is_group,
                                                                    messages: Vec::new(),
                                                                    vanish: None,
                                                                });
                                                            }
                                                        }
                                                    }
                                                }
                                                crate::chat::merge_previews_for_account(
                                                    &mut ws_threads,
                                                    &ev.payload,
                                                    Some(&ws_uin),
                                                );
                                                ws_threads.retain(|t| !t.messages.is_empty());
                                                if !ws_threads.is_empty()
                                                    && session_matches_activation(
                                                        &s_snap, &ws_uin, ws_gen,
                                                    )
                                                {
                                                    let _ = gui_tx_ws.send(
                                                        GuiEvent::LiveThreadsUpdated {
                                                            account: ws_uin.clone(),
                                                            epoch: ws_gen,
                                                            threads: ws_threads.clone(),
                                                        },
                                                    );
                                                    ctx_ws.request_repaint();
                                                    let needs_resolve = ws_threads.iter().any(|t| {
                                                        !t.presentation.contact_name
                                                            && (t.name.is_empty()
                                                                || crate::chat::is_placeholder_thread_name(&t.name, &t.id)
                                                                || crate::chat::is_generic_thread_name(&t.name))
                                                    });
                                                    if needs_resolve {
                                                        let s_bg = s_snap.clone();
                                                        let uin_bg = ws_uin.clone();
                                                        let gui_tx_bg = gui_tx_ws.clone();
                                                        let ctx_bg = ctx_ws.clone();
                                                        tokio::spawn(async move {
                                                            let mut resolved = ws_threads;
                                                            crate::chat::resolve_thread_names(
                                                                &s_bg,
                                                                &mut resolved,
                                                            )
                                                            .await;
                                                            if session_matches_activation(
                                                                &s_bg, &uin_bg, ws_gen,
                                                            ) {
                                                                let _ = gui_tx_bg.send(
                                                                    GuiEvent::ThreadsUpdated {
                                                                        account: uin_bg,
                                                                        epoch: ws_gen,
                                                                        threads: resolved,
                                                                    },
                                                                );
                                                                ctx_bg.request_repaint();
                                                            }
                                                        });
                                                    }
                                                }
                                            }
                                        }
                                        Ok(None) => {
                                            ws_rx = None;
                                            tokio::time::sleep(Duration::from_secs(2)).await;
                                        }
                                        Err(_) => {}
                                    }
                                } else {
                                    tokio::time::sleep(Duration::from_secs(2)).await;
                                }
                            } else {
                                ws_rx = None;
                                ws_sek.clear();
                                ws_uin.clear();
                                tokio::time::sleep(Duration::from_secs(3)).await;
                            }
                        }
                    });
                }



                // Inactive accounts keep a passive socket so they still notify (multi-account).
                {
                    let gui_tx_bg = gui_tx.clone();
                    let ctx_bg = wake_ctx.clone();
                    let sink: crate::background_accounts::ActivitySink =
                        std::sync::Arc::new(move |activity| {
                            // A closed UI channel means the app is shutting down.
                            let _ = gui_tx_bg.send(GuiEvent::BackgroundAccountActivity(activity));
                            ctx_bg.request_repaint();
                        });
                    tokio::spawn(crate::background_accounts::supervise(session.clone(), sink));
                }


                let mut current_qr_task: Option<tokio::task::JoinHandle<()>> = None;
                let mut current_password_task: Option<tokio::task::JoinHandle<()>> = None;

                let media_decode_sem = std::sync::Arc::new(tokio::sync::Semaphore::new(
                    crate::media_resources::ACTIVE_JOBS,
                ));
                let media_fetch_sem = std::sync::Arc::new(tokio::sync::Semaphore::new(16));
                let _video_thumb_sem = std::sync::Arc::new(tokio::sync::Semaphore::new(2));
                #[derive(Clone, Copy)]
                struct HistoryLoadRequest {
                    is_group: bool,
                    have: usize,
                    user_initiated: bool,
                }
                struct HistoryLoadInflightEntry {
                    owner_id: u64,
                    followup_explicit: Option<HistoryLoadRequest>,
                    followup_refresh: Option<HistoryLoadRequest>,
                }
                let history_load_seq =
                    std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1));
                let history_wipe_gen =
                    std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
                let history_wipe_gate = std::sync::Arc::new(std::sync::Mutex::new(()));
                // Tier 4 locks for LoadGroupHistory coalescing, DB window, cloud resume, and pending writes.
                let history_load_inflight = std::sync::Arc::new(std::sync::Mutex::new(
                    std::collections::HashMap::<(u64, u64, String), HistoryLoadInflightEntry>::new(),
                ));
                let history_db_min_window = std::sync::Arc::new(std::sync::Mutex::new(
                    std::collections::HashMap::<(u64, u64, String), usize>::new(),
                ));
                let history_cloud_resume = std::sync::Arc::new(std::sync::Mutex::new(
                    std::collections::HashMap::<(u64, u64, String), (String, bool)>::new(),
                ));
                let history_pending_persist = std::sync::Arc::new(std::sync::Mutex::new(
                    std::collections::HashMap::<(u64, u64, String), Thread>::new(),
                ));
                let _backup_image_sem = std::sync::Arc::new(tokio::sync::Semaphore::new(2));
                let (persist_tx, persist_rx) =
                    std::sync::mpsc::channel::<(String, u64, Vec<Thread>)>();
                let _ = std::thread::Builder::new()
                    .name("persist-threads".into())
                    .spawn(move || {
                        while let Ok((mut uin, mut epoch, mut snapshot)) = persist_rx.recv() {
                            while let Ok((next_uin, next_epoch, next_snapshot)) =
                                persist_rx.try_recv()
                            {
                                if next_uin == uin && next_epoch == epoch {
                                    snapshot = next_snapshot;
                                } else {
                                    if crate::account_manager::is_safe_uin(&uin)
                                        && uin == crate::account_manager::active_uin()
                                        && epoch == crate::account_manager::account_epoch()
                                    {
                                        let _ = crate::chat::persist_account_threads_and_summary(
                                            &uin,
                                            &snapshot,
                                            true,
                                        );
                                    }
                                    uin = next_uin;
                                    epoch = next_epoch;
                                    snapshot = next_snapshot;
                                }
                            }
                            if crate::account_manager::is_safe_uin(&uin)
                                && uin == crate::account_manager::active_uin()
                                && epoch == crate::account_manager::account_epoch()
                            {
                                let _ = crate::chat::persist_account_threads_and_summary(
                                    &uin,
                                    &snapshot,
                                    true,
                                );
                            }
                        }
                    });
                while let Some(cmd) = cmd_rx.recv().await {
                    match cmd {
                        ref cmd @ (WorkerCmd::RefreshThreads | WorkerCmd::RefreshThreadsManual) => {
                            let manual = matches!(cmd, WorkerCmd::RefreshThreadsManual);
                            let req_epoch = crate::account_manager::account_epoch();
                            let session_clone = session.clone();
                            let poll_clone = poll_state.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let mut s = session_clone.lock().await.clone();
                                let expected_uin = s
                                    .login
                                    .as_ref()
                                    .map(|l| l.uin.clone())
                                    .unwrap_or_default();
                                if s.login.is_some()
                                    && session_matches_activation(&s, &expected_uin, req_epoch)
                                {
                                    match s.session_status().await {
                                        crate::session::SessionStatus::Valid => {}
                                        crate::session::SessionStatus::Expired => {
                                            if QR_LOGIN_ACTIVE.load(std::sync::atomic::Ordering::SeqCst)
                                                || !session_matches_activation(&s, &expected_uin, req_epoch)
                                            {
                                                return;
                                            }
                                            {
                                                let mut sl = session_clone.lock().await;
                                                if !sl
                                                    .login
                                                    .as_ref()
                                                    .is_some_and(|l| l.uin == expected_uin)
                                                    || crate::account_manager::account_epoch()
                                                        != req_epoch
                                                {
                                                    return;
                                                }
                                                sl.mark_expired();
                                                let _ = sl.save_to_file("session.json");
                                                sl.logout();
                                            }
                                            if crate::account_manager::account_epoch() == req_epoch
                                                && !QR_LOGIN_ACTIVE.swap(true, std::sync::atomic::Ordering::SeqCst)
                                            {
                                                let _ = gui_tx_clone.send(GuiEvent::SessionExpired(
                                                    "Phiên đăng nhập (zpw_sek) đã hết hạn trên máy chủ Zalo"
                                                        .into(),
                                                ));
                                                ctx_clone.request_repaint();
                                                if let Some(tx) = WORKER_TX.get() {
                                                    let _ = tx.send(WorkerCmd::RequestQr);
                                                }
                                            }
                                            return;
                                        }
                                        crate::session::SessionStatus::Unreachable => {
                                            if !session_matches_activation(&s, &expected_uin, req_epoch) {
                                                return;
                                            }
                                            crate::logger::log_error(
                                                "gui::refresh_threads",
                                                "không kết nối được máy chủ Zalo",
                                            );
                                            let _ = gui_tx_clone.send(GuiEvent::SessionUnreachable(
                                                "Không kết nối được máy chủ Zalo".into(),
                                            ));
                                            ctx_clone.request_repaint();
                                            return;
                                        }
                                    }
                                    if !session_matches_activation(&s, &expected_uin, req_epoch) {
                                        return;
                                    }
                                    if let Some((uid, name)) = s.sync_profile_me().await {
                                        if crate::account_manager::account_epoch() != req_epoch
                                            || !session_matches_active(&s)
                                        {
                                            return;
                                        }
                                        let synced = s.login.clone().unwrap_or_default();
                                        {
                                            let mut sl = session_clone.lock().await;
                                            if !sl.login.as_ref().is_some_and(|l| {
                                                l.uin == expected_uin || l.uin == uid
                                            }) || crate::account_manager::account_epoch()
                                                != req_epoch
                                            {
                                                return;
                                            }
                                            if let Some(ref mut li) = sl.login {
                                                li.uin = uid.clone();
                                                if !name.is_empty() {
                                                    li.display_name = name.clone();
                                                }
                                                if !synced.avatar.is_empty() {
                                                    li.avatar = synced.avatar.clone();
                                                }
                                                if !synced.phone.is_empty() {
                                                    li.phone = synced.phone.clone();
                                                }
                                            }
                                            let _ = sl.save_to_file("session.json");
                                        }
                                        let name = if name.is_empty() {
                                            synced.display_name.clone()
                                        } else {
                                            name
                                        };
                                        let u_ava = s
                                            .login
                                            .as_ref()
                                            .map(|l| l.avatar.clone())
                                            .filter(|a| !a.is_empty());
                                        let _ = gui_tx_clone.send(GuiEvent::LoginSuccess {
                                            name,
                                            uin: uid,
                                            avatar: u_ava,
                                        });
                                    }
                                    let refresh_uin = s
                                        .login
                                        .as_ref()
                                        .map(|l| l.uin.as_str())
                                        .unwrap_or_default()
                                        .to_string();
                                    if !session_matches_activation(&s, &refresh_uin, req_epoch) {
                                        return;
                                    }
                                    let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(
                                        "⏳ Đang làm mới danh bạ & nhóm từ máy chủ Zalo (1/3)…".into(),
                                    ));
                                    ctx_clone.request_repaint();
                                    let mut list = crate::chat::load_threads_cache_for(&refresh_uin);
                                    for thread in &mut list {
                                        thread.messages = Vec::new();
                                    }
                                    let mut errors = Vec::new();
                                    match crate::chat::get_friends(&s).await {
                                        Ok(friends) => {
                                            let friend_ids: std::collections::HashSet<String> = friends
                                                .iter()
                                                .filter(|ft| ft.presentation.is_friend == Some(true))
                                                .map(|ft| ft.id.clone())
                                                .collect();
                                            for ft in friends {
                                                if let Some(ex) = list.iter_mut().find(|t| t.id == ft.id) {
                                                    crate::chat::adopt_thread_name(
                                                        ex,
                                                        ft.name,
                                                        ft.presentation.contact_name,
                                                    );
                                                    if crate::chat::should_replace_avatar(
                                                        ex.avatar.as_deref(),
                                                        ft.avatar.as_deref(),
                                                    ) {
                                                        ex.avatar = ft.avatar;
                                                    }
                                                    ex.is_group = ex.is_group || ft.is_group;
                                                    if ft.presentation.is_friend.is_some() {
                                                        ex.presentation.is_friend = ft.presentation.is_friend;
                                                    }
                                                } else {
                                                    list.push(ft);
                                                }
                                            }
                                            if !friend_ids.is_empty() {
                                                let s2m = s.login.as_ref().map(|l| l.send2me_id.as_str()).unwrap_or_default();
                                                for t in &mut list {
                                                    if !t.is_group && !crate::chat::is_cloud_thread(t, s2m) && !crate::chat::is_oa_or_system_thread(t) {
                                                        t.presentation.is_friend = Some(friend_ids.contains(&t.id));
                                                    }
                                                }
                                                if session_matches_activation(&s, &refresh_uin, req_epoch) {
                                                    let _ = gui_tx_clone.send(GuiEvent::FriendsLoaded {
                                                        account: refresh_uin.clone(),
                                                        epoch: req_epoch,
                                                        ids: friend_ids,
                                                    });
                                                }
                                            }
                                        }
                                        Err(e) => {
                                            crate::logger::log_error("gui::refresh_friends", &e.to_string());
                                            errors.push(format!("Danh bạ: {e}"));
                                        }
                                    }
                                    let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(
                                        "⏳ Đang tải danh sách nhóm Zalo (2/3)…".into(),
                                    ));
                                    ctx_clone.request_repaint();
                                    match crate::chat::get_groups(&s).await {
                                        Ok(groups) => {
                                            for gt in groups {
                                                if let Some(ex) = list.iter_mut().find(|t| t.id == gt.id) {
                                                    if !gt.name.is_empty() {
                                                        ex.name = gt.name;
                                                    }
                                                    if crate::chat::should_replace_avatar(
                                                        ex.avatar.as_deref(),
                                                        gt.avatar.as_deref(),
                                                    ) {
                                                        ex.avatar = gt.avatar;
                                                    }
                                                    ex.presentation.posting_restricted = gt.presentation.posting_restricted;
                                                    ex.is_group = true;
                                                } else {
                                                    list.push(gt);
                                                }
                                            }
                                        }
                                        Err(e) => {
                                            crate::logger::log_error("gui::refresh_groups", &e.to_string());
                                            errors.push(format!("Nhóm: {e}"));
                                        }
                                    }
                                    crate::chat::with_account_storage_lock(|| {
                                        let db_path = crate::store::db_path_for_account(&refresh_uin);
                                        if let Ok(mut store) = crate::store::MessageStore::open(&db_path) {
                                            if store.ensure_storage_owner(&refresh_uin).is_ok() {
                                                let _ = store.hydrate_thread_summaries(&mut list);
                                            }
                                        }
                                    });
                                    if !session_matches_activation(&s, &refresh_uin, req_epoch) {
                                        return;
                                    }
                                    let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(
                                        format!("⏳ Đang làm mới tin nhắn cho {} hội thoại (3/3)…", list.len()),
                                    ));
                                    ctx_clone.request_repaint();
                                    let mut fresh_ps = crate::chat::PollState::default();
                                    if let Err(e) =
                                        crate::chat::poll_gui_messages(&s, &mut fresh_ps, &mut list)
                                            .await
                                    {
                                        crate::logger::log_error("gui::refresh_poll", &e.to_string());
                                        errors.push(format!("Tin nhắn: {e}"));
                                    }
                                    if !session_matches_activation(&s, &refresh_uin, req_epoch) {
                                        return;
                                    }
                                    {
                                        let mut ps = poll_clone.lock().await;
                                        *ps = fresh_ps;
                                    }
                                    sync_mute_snapshot_for_session(
                                        &s,
                                        &mut list,
                                        &gui_tx_clone,
                                    )
                                    .await;
                                    if let Ok(pinned_resp) = crate::chat::get_pinned(&s).await {
                                        if let Some(pids) = crate::chat::parse_pinned_conversations_checked(&pinned_resp) {
                                            crate::chat::apply_pinned_threads(&mut list, &pids);
                                            if session_matches_activation(&s, &refresh_uin, req_epoch) {
                                                let _ = gui_tx_clone.send(GuiEvent::PinnedSnapshotSynced {
                                                    account: refresh_uin.clone(),
                                                    epoch: req_epoch,
                                                    pinned_ids: pids,
                                                });
                                            }
                                        }
                                    }
                                    if session_matches_activation(&s, &refresh_uin, req_epoch) {
                                        spawn_archived_chat_sync_for_session(&s, &gui_tx_clone, &ctx_clone);
                                    }
                                    let total_msgs: usize =
                                        list.iter().map(|t| t.messages.len()).sum();
                                    let n_threads = list.len();
                                    if session_matches_activation(&s, &refresh_uin, req_epoch) {
                                        let _ = gui_tx_clone.send(GuiEvent::ThreadsUpdated {
                                            account: refresh_uin,
                                            epoch: req_epoch,
                                            threads: list,
                                        });
                                        let _ = gui_tx_clone.send(GuiEvent::RefreshFinished {
                                            threads: n_threads,
                                            messages: total_msgs,
                                            errors,
                                            manual,
                                        });
                                        ctx_clone.request_repaint();
                                    }
                                }
                            });
                        }
                        WorkerCmd::FetchStickerImage { key, url } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            let decode_sem = media_decode_sem.clone();
                            let fetch_sem = media_fetch_sem.clone();
                            if key.starts_with("stk_99901_") {
                                if let Some(sid) = key
                                    .strip_prefix("stk_99901_")
                                    .and_then(|s| s.parse::<u64>().ok())
                                {
                                    if let Some((_lbl, png_bytes, _gif)) = get_ami_fat_cat_gif(sid)
                                    {
                                        if let Ok(dyn_img) = image::load_from_memory(png_bytes) {
                                            let rgba = dyn_img.to_rgba8();
                                            let size =
                                                [rgba.width() as usize, rgba.height() as usize];
                                            let pixels = rgba.as_flat_samples();
                                            let color_img =
                                                RgbaImage::from_rgba_unmultiplied(
                                                    size,
                                                    pixels.as_slice(),
                                                );
                                            let _ = gui_tx.send(GuiEvent::StickerImageReady {
                                                key,
                                                image: color_img,
                                            });
                                            wake_ctx.request_repaint();
                                        }
                                        continue;
                                    }
                                }
                            }
                            tokio::spawn(async move {
                                let cache_dir = if key.starts_with("hd_") {
                                    crate::storage_manager::ensure_media_category_dir(
                                        &crate::account_manager::active_uin(),
                                        crate::storage_manager::MediaCategory::Photos,
                                    )
                                } else {
                                    crate::account_manager::ensure_media_cache_dir()
                                };
                                let cache_path = cache_dir.join(format!("{key}.png"));

                                let (bytes_opt, from_network, permanent_fail, decode_hint) =
                                    if let Ok(disk_bytes) = std::fs::read(&cache_path) {
                                        (Some(disk_bytes), false, false, url.clone())
                                    } else if !url.starts_with("http://")
                                        && !url.starts_with("https://")
                                    {
                                        let file_path = url.strip_prefix("local://").unwrap_or(&url);
                                        (std::fs::read(file_path).ok(), false, false, url.clone())
                                    } else {
                                        let Ok(_fetch_permit) = fetch_sem.acquire_owned().await else {
                                            return;
                                        };
                                        let client = { session_clone.lock().await.clone().http };
                                        let fetch_url = crate::store::jxl_to_jpg_url(&url);
                                        let photo_preview = key.starts_with("thumb_");
                                        let log_response = |status: reqwest::StatusCode| {
                                            if photo_preview {
                                                crate::logger::log_sync(&format!(
                                                    "image preview request failed: HTTP {}",
                                                    status.as_u16()
                                                ));
                                            }
                                        };
                                        let mut permanent = false;
                                        let mut hint = fetch_url.clone();
                                        let mut body = match client
                                            .get(&fetch_url)
                                            .timeout(std::time::Duration::from_secs(12))
                                            .header("Accept", "image/avif,image/webp,image/apng,image/*,*/*;q=0.8")
                                            .header("Referer", crate::endpoints::CHAT_REFERER)
                                            .send()
                                            .await
                                        {
                                            Ok(resp) if resp.status().is_success() => {
                                                resp.bytes().await.ok()
                                            }
                                            Ok(resp) => {
                                                log_response(resp.status());
                                                if matches!(resp.status().as_u16(), 403 | 404 | 410) {
                                                    permanent = true;
                                                }
                                                None
                                            }
                                            Err(err) => {
                                                if photo_preview {
                                                    crate::logger::log_sync(if err.is_timeout() {
                                                        "image preview request timed out"
                                                    } else {
                                                        "image preview request failed before HTTP response"
                                                    });
                                                }
                                                None
                                            }
                                        };
                                        if body.is_none() && fetch_url != url {
                                            hint = url.clone();
                                            body = match client
                                                .get(&url)
                                                .timeout(std::time::Duration::from_secs(12))
                                                .header("Accept", "image/avif,image/webp,image/apng,image/*,*/*;q=0.8")
                                                .header("Referer", crate::endpoints::CHAT_REFERER)
                                                .send()
                                                .await
                                            {
                                                Ok(resp) if resp.status().is_success() => {
                                                    permanent = false;
                                                    resp.bytes().await.ok()
                                                }
                                                Ok(resp) => {
                                                    log_response(resp.status());
                                                    if !matches!(resp.status().as_u16(), 403 | 404 | 410) {
                                                        permanent = false;
                                                    }
                                                    None
                                                }
                                                Err(_) => {
                                                    permanent = false;
                                                    None
                                                }
                                            };
                                        }
                                        (body.map(|b| b.to_vec()), true, permanent, hint)
                                    };
                                let Some(bytes) = bytes_opt else {
                                    let _ = gui_tx_clone.send(GuiEvent::StickerImageFailed {
                                        key,
                                        permanent: permanent_fail,
                                    });
                                    ctx_clone.request_repaint();
                                    return;
                                };

                                let Ok(_decode_permit) = decode_sem.acquire_owned().await else {
                                    let _ = gui_tx_clone.send(GuiEvent::StickerImageFailed {
                                        key,
                                        permanent: false,
                                    });
                                    ctx_clone.request_repaint();
                                    return;
                                };
                                let fail_tx = gui_tx_clone.clone();
                                let fail_ctx = ctx_clone.clone();
                                let fail_key = key.clone();
                                let join_res = tokio::task::spawn_blocking(move || {
                                    let _permit_guard = _decode_permit;
                                    let is_svg = bytes.len() >= 5
                                        && (bytes.starts_with(b"<svg")
                                            || bytes.starts_with(b"<?xml")
                                            || bytes.windows(5).any(|w| w == b"<svg "));
                                    if is_svg {
                                        // SVG không decode được bằng image crate: fail vĩnh viễn,
                                        // không xoá cache, bubble hiển thị link fallback (#5508).
                                        let _ = gui_tx_clone.send(GuiEvent::StickerImageFailed {
                                            key,
                                            permanent: true,
                                        });
                                        ctx_clone.request_repaint();
                                        return;
                                    }
                                    let decoded = decode_image_with_fallback(&bytes, &decode_hint);
                                    let Some((mut dyn_img, transcoded_png)) = decoded else {
                                        if key.starts_with("thumb_") {
                                            crate::logger::log_sync("image preview decode failed");
                                        }
                                        if !from_network {
                                            // Corrupt cache entry: drop it so the next request refetches.
                                            let _ = std::fs::remove_file(&cache_path);
                                        }
                                        let _ = gui_tx_clone.send(GuiEvent::StickerImageFailed {
                                            key,
                                            permanent: false,
                                        });
                                        ctx_clone.request_repaint();
                                        return;
                                    };
                                    if from_network {
                                        let to_cache = transcoded_png.as_deref().unwrap_or(&bytes);
                                        let _ = std::fs::write(&cache_path, to_cache);
                                    }
                                    let max_dim = target_decode_max_dim(&key);
                                    if !key.starts_with("ava_")
                                        && (dyn_img.width() > max_dim || dyn_img.height() > max_dim)
                                    {
                                        dyn_img = dyn_img.thumbnail(max_dim, max_dim);
                                    }
                                    {
                                        let mut rgba = dyn_img.to_rgba8();
                                        // Apply smooth anti-aliased circular alpha mask for avatar textures (`ava_*`)
                                        if key.starts_with("ava_") {
                                            let side = rgba.width().min(rgba.height()).clamp(32, 160);
                                            let x0 = (rgba.width() - side) / 2;
                                            let y0 = (rgba.height() - side) / 2;
                                            let cropped = image::imageops::crop_imm(
                                                &rgba, x0, y0, side, side,
                                            )
                                            .to_image();
                                            rgba = if side > 128 {
                                                image::imageops::resize(
                                                    &cropped,
                                                    128,
                                                    128,
                                                    image::imageops::FilterType::Triangle,
                                                )
                                            } else {
                                                cropped
                                            };
                                            let w = rgba.width() as f32;
                                            let h = rgba.height() as f32;
                                            let cx = (w - 1.0) * 0.5;
                                            let cy = (h - 1.0) * 0.5;
                                            let r = w.min(h) * 0.5;
                                            for (x, y, px) in rgba.enumerate_pixels_mut() {
                                                let dx = x as f32 - cx;
                                                let dy = y as f32 - cy;
                                                let dist = (dx * dx + dy * dy).sqrt();
                                                if dist > r {
                                                    px[3] = 0;
                                                } else if dist > r - 1.4 {
                                                    let cov = ((r - dist) / 1.4).clamp(0.0, 1.0);
                                                    px[3] = (px[3] as f32 * cov) as u8;
                                                }
                                            }
                                        }
                                        let size =
                                            [rgba.width() as usize, rgba.height() as usize];
                                        let pixels = rgba.as_flat_samples();
                                        let color_img = RgbaImage::from_rgba_unmultiplied(
                                            size,
                                            pixels.as_slice(),
                                        );
                                        let _ = gui_tx_clone.send(GuiEvent::StickerImageReady {
                                            key,
                                            image: color_img,
                                        });
                                        ctx_clone.request_repaint();
                                    }
                                })
                                .await;
                                if join_res.is_err() {
                                    let _ = fail_tx.send(GuiEvent::StickerImageFailed {
                                        key: fail_key,
                                        permanent: false,
                                    });
                                    fail_ctx.request_repaint();
                                }
                            });
                        }
                        WorkerCmd::LoginPassword { phone, pass } => {
                            let session_clone = session.clone();
                            let poll_clone = poll_state.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            if let Some(task) = current_password_task.take() {
                                task.abort();
                            }
                            current_password_task = Some(tokio::spawn(async move {
                                let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(
                                    "Đang xác thực tài khoản…".into(),
                                ));
                                ctx_clone.request_repaint();
                                let mut s = session_clone.lock().await;
                                match crate::login::login_by_password(&mut s, &phone, &pass, "VN")
                                    .await
                                {
                                    Ok(_) => {
                                        QR_LOGIN_ACTIVE.store(false, std::sync::atomic::Ordering::SeqCst);
                                        bump_poll_reset_epoch();
                                        if let Ok(info) = crate::login::get_login_info(&s).await {
                                            if let Some(cfg) = info.get("data") {
                                                crate::login::apply_login_config(&mut s, cfg);
                                                s.apply_server_info(cfg);
                                                // Labels the account when no profile name is known.
                                                if let Some(ref mut li) = s.login {
                                                    li.phone = crate::session::display_phone(&phone);
                                                }
                                                let _ = s.save_to_file("session.json");

                                                let uin = s
                                                    .login
                                                    .as_ref()
                                                    .map(|l| l.uin.clone())
                                                    .unwrap_or_default();
                                                crate::account_manager::set_active_uin(&uin);
                                                let login_epoch =
                                                    crate::account_manager::account_epoch();
                                                reset_archived_chat_version();
                                                crate::history_sync::reset_for_account_switch();
                                                if let Ok(mut kt) = KNOWN_THREADS.lock() {
                                                    *kt = (String::new(), 0, Vec::new());
                                                }
                                                if let Ok(mut vt) = VANISH_THREADS.lock() {
                                                    *vt = (String::new(), 0, Vec::new());
                                                }
                                                let _ = crate::account_manager::save_current_account_snapshot(&uin);
                                                let name = s
                                                    .login
                                                    .as_ref()
                                                    .map(|l| l.display_name.clone())
                                                    .unwrap_or_default();
                                                let u_ava = s
                                                    .login
                                                    .as_ref()
                                                    .map(|l| l.avatar.clone())
                                                    .filter(|a| !a.is_empty());
                                                let _ = gui_tx_clone.send(GuiEvent::LoginSuccess {
                                                    name,
                                                    uin: uin.clone(),
                                                    avatar: u_ava,
                                                });
                                                ctx_clone.request_repaint();

                                                let mut list: Vec<Thread> = Vec::new();
                                                if let Ok(friends) =
                                                    crate::chat::get_friends(&s).await
                                                {
                                                    for ft in friends {
                                                        if let Some(ex) =
                                                            list.iter_mut().find(|t| t.id == ft.id)
                                                        {
                                                            crate::chat::adopt_thread_name(
                                                                ex,
                                                                ft.name,
                                                                ft.presentation.contact_name,
                                                            );
                                                            if crate::chat::should_replace_avatar(
                                                                ex.avatar.as_deref(),
                                                                ft.avatar.as_deref(),
                                                            ) {
                                                                ex.avatar = ft.avatar;
                                                            }
                                                            ex.is_group =
                                                                ex.is_group || ft.is_group;
                                                        } else {
                                                            list.push(ft);
                                                        }
                                                    }
                                                }
                                                if let Ok(groups) =
                                                    crate::chat::get_groups(&s).await
                                                {
                                                    for gt in groups {
                                                        if let Some(ex) =
                                                            list.iter_mut().find(|t| t.id == gt.id)
                                                        {
                                                            if !gt.name.is_empty() {
                                                                ex.name = gt.name;
                                                            }
                                                            if crate::chat::should_replace_avatar(
                                                                ex.avatar.as_deref(),
                                                                gt.avatar.as_deref(),
                                                            ) {
                                                                ex.avatar = gt.avatar;
                                                            }
                                                            ex.presentation.posting_restricted = gt.presentation.posting_restricted;
                                                            ex.is_group = true;
                                                        } else {
                                                            list.push(gt);
                                                        }
                                                    }
                                                }
                                                let db_path = crate::store::db_path_for_account(&uin);
                                                crate::store::load_history_into_threads(
                                                    &db_path,
                                                    &mut list,
                                                    crate::store::MessageStore::PRELOAD_MSGS,
                                                );
                                                {
                                                    let mut ps = poll_clone.lock().await;
                                                    *ps = crate::chat::PollState::default();
                                                    let _ = crate::chat::poll_new_messages(
                                                        &s, &mut ps, &mut list,
                                                    )
                                                    .await;
                                                }
                                                sync_mute_snapshot_for_session(
                                                    &s,
                                                    &mut list,
                                                    &gui_tx_clone,
                                                )
                                                .await;
                                                spawn_archived_chat_sync_for_session(
                                                    &s,
                                                    &gui_tx_clone,
                                                    &ctx_clone,
                                                );
                                                let sync_snapshot = list.clone();
                                                if session_matches_activation(&s, &uin, login_epoch) {
                                                    let _ = gui_tx_clone
                                                        .send(GuiEvent::ThreadsUpdated {
                                                            account: uin.clone(),
                                                            epoch: login_epoch,
                                                            threads: list,
                                                        });
                                                    ctx_clone.request_repaint();

                                                    // Automatically sync Cloud/Group messages upon password login without spamming phone prompt (#73)
                                                    if let Some(wtx) = WORKER_TX.get() {
                                                        let _ = wtx.send(
                                                            WorkerCmd::SyncPhoneMessages {
                                                                threads: sync_snapshot,
                                                                send_phone_prompt: false,
                                                            },
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        let _ = gui_tx_clone
                                            .send(GuiEvent::LoginFailed(e.to_string()));
                                        ctx_clone.request_repaint();
                                    }
                                }
                            }));
                        }
                        WorkerCmd::PickAttachments { mode } => {
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::task::spawn_blocking(move || {
                                let Some(paths) = super::attachments::pick_attachments(mode) else {
                                    return;
                                };
                                let batch = super::attachments::prepare_batch(paths);
                                let _ = gui_tx_clone.send(GuiEvent::AttachmentsPrepared(batch));
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::RequestQr => {
                            if let Some(rem) = qr_cooldown_remaining_secs() {
                                let _ = gui_tx.send(GuiEvent::QrFailed(format!(
                                    "Zalo đang giới hạn tạo mã QR — vui lòng đợi {rem} giây rồi thử lại (18012)"
                                )));
                                wake_ctx.request_repaint();
                                continue;
                            }
                            QR_LOGIN_ACTIVE.store(true, std::sync::atomic::Ordering::SeqCst);
                            crate::account_manager::set_active_uin("");
                            reset_archived_chat_version();
                            if let Some(task) = current_qr_task.take() {
                                task.abort();
                            }
                            let session_clone = session.clone();
                            let poll_clone = poll_state.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();

                            let handle = tokio::spawn(async move {
                                {
                                    let mut s = session_clone.lock().await;
                                    s.logout();
                                }
                                {
                                    let mut ps = poll_clone.lock().await;
                                    *ps = crate::chat::PollState::default();
                                }
                                let _ = gui_tx_clone
                                    .send(GuiEvent::StatusUpdate("Đang xin mã QR mới…".into()));
                                ctx_clone.request_repaint();

                                let s_snap = { session_clone.lock().await.clone() };
                                let q_res = crate::qr::request_qr(&s_snap, "vi").await;

                                match q_res {
                                    Ok(q) => {
                                        let Some(img) = build_qr_color_image(&q) else {
                                            let _ = gui_tx_clone.send(GuiEvent::QrFailed(
                                                "Không thể tạo ảnh mã QR từ phản hồi máy chủ".into(),
                                            ));
                                            ctx_clone.request_repaint();
                                            return;
                                        };
                                        let _ = gui_tx_clone.send(GuiEvent::QrReady {
                                            qr_login: q.clone(),
                                            qr_image: img,
                                        });
                                        ctx_clone.request_repaint();

                                        match crate::qr::wait_for_scan(&s_snap, &q).await {
                                            Ok(scanned) => {
                                                let scanned_name = scanned
                                                    .get("display_name")
                                                    .or_else(|| scanned.get("displayName"))
                                                    .and_then(|v| v.as_str())
                                                    .map(str::trim)
                                                    .unwrap_or_default()
                                                    .to_string();
                                                let scanned_avatar = scanned
                                                    .get("avatar")
                                                    .and_then(|v| v.as_str())
                                                    .map(str::trim)
                                                    .unwrap_or_default()
                                                    .to_string();
                                                let name = if scanned_name.is_empty() {
                                                    "Zalo User"
                                                } else {
                                                    scanned_name.as_str()
                                                };
                                                let _ =
                                                    gui_tx_clone.send(GuiEvent::QrScanned {
                                                        name: name.to_string(),
                                                    });
                                                ctx_clone.request_repaint();

                                                match crate::qr::confirm(&s_snap, &q).await {
                                                    Ok(resp) => {
                                                        QR_LOGIN_ACTIVE.store(false, std::sync::atomic::Ordering::SeqCst);
                                                        bump_poll_reset_epoch();
                                                        let mut s = session_clone.lock().await;
                                                        if let Some(sek) =
                                                            crate::qr::extract_zpw_sek(&resp)
                                                        {
                                                            s.set_zpw_sek(sek);
                                                        }
                                                        if let Some(data) = resp.get("data") {
                                                            crate::login::apply_login_config(
                                                                &mut s, data,
                                                            );
                                                        }
                                                        let _ = s.save_to_file("session.json");

                                                        if let Ok(info) =
                                                            crate::login::get_login_info(&s).await
                                                        {
                                                            if let Some(cfg) = info.get("data") {
                                                                crate::login::apply_login_config(
                                                                    &mut s, cfg,
                                                                );
                                                                s.apply_server_info(cfg);
                                                            }
                                                        }
                                                        let _ = s.sync_profile_me().await;
                                                        // name; the scan result already named the
                                                        // account, so keep it rather than leaving
                                                        // the account labelled by its id.
                                                        if let Some(ref mut li) = s.login {
                                                            if li.display_name.trim().is_empty() {
                                                                li.display_name = scanned_name.clone();
                                                            }
                                                            if li.avatar.trim().is_empty() {
                                                                li.avatar = scanned_avatar.clone();
                                                            }
                                                        }
                                                        let _ = s.save_to_file("session.json");

                                                        let uin = s
                                                            .login
                                                            .as_ref()
                                                            .map(|l| l.uin.clone())
                                                            .unwrap_or_default();
                                                        crate::account_manager::set_active_uin(&uin);
                                                        let login_epoch =
                                                            crate::account_manager::account_epoch();
                                                        reset_archived_chat_version();
                                                        crate::history_sync::reset_for_account_switch();
                                                        if let Ok(mut kt) = KNOWN_THREADS.lock() {
                                                            *kt = (String::new(), 0, Vec::new());
                                                        }
                                                        if let Ok(mut vt) = VANISH_THREADS.lock() {
                                                            *vt = (String::new(), 0, Vec::new());
                                                        }
                                                        // Best effort: list the account in the
                                                        // account menu before its first switch.
                                                        let _ = crate::account_manager::save_current_account_snapshot(&uin);
                                                        crate::background_accounts::request_reconcile();
                                                        let dname = s
                                                            .login
                                                            .as_ref()
                                                            .map(|l| l.display_name.clone())
                                                            .unwrap_or_default();
                                                        let u_ava = s
                                                            .login
                                                            .as_ref()
                                                            .map(|l| l.avatar.clone())
                                                            .filter(|a| !a.is_empty());
                                                        let _ = gui_tx_clone.send(
                                                            GuiEvent::LoginSuccess {
                                                                name: dname,
                                                                uin: uin.clone(),
                                                                avatar: u_ava,
                                                            },
                                                        );
                                                        ctx_clone.request_repaint();

                                                        let mut list: Vec<Thread> = Vec::new();
                                                        if let Ok(friends) =
                                                            crate::chat::get_friends(&s).await
                                                        {
                                                            let friend_ids: std::collections::HashSet<String> = friends
                                                                .iter()
                                                                .filter(|ft| ft.presentation.is_friend == Some(true))
                                                                .map(|ft| ft.id.clone())
                                                                .collect();
                                                            for ft in friends {
                                                                if let Some(ex) = list
                                                                    .iter_mut()
                                                                    .find(|t| t.id == ft.id)
                                                                {
                                                                    crate::chat::adopt_thread_name(
                                                                        ex,
                                                                        ft.name,
                                                                        ft.presentation.contact_name,
                                                                    );
                                                                    if crate::chat::should_replace_avatar(
                                                                        ex.avatar.as_deref(),
                                                                        ft.avatar.as_deref(),
                                                                    ) {
                                                                        ex.avatar = ft.avatar;
                                                                    }
                                                                    ex.is_group =
                                                                        ex.is_group || ft.is_group;
                                                                    if ft.presentation.is_friend.is_some() {
                                                                        ex.presentation.is_friend = ft.presentation.is_friend;
                                                                    }
                                                                } else {
                                                                    list.push(ft);
                                                                }
                                                            }
                                                            if !friend_ids.is_empty() {
                                                                let s2m = s.login.as_ref().map(|l| l.send2me_id.as_str()).unwrap_or_default();
                                                                for t in &mut list {
                                                                    if !t.is_group && !crate::chat::is_cloud_thread(t, s2m) && !crate::chat::is_oa_or_system_thread(t) {
                                                                        t.presentation.is_friend = Some(friend_ids.contains(&t.id));
                                                                    }
                                                                }
                                                                if session_matches_activation(&s, &uin, login_epoch) {
                                                                    let _ = gui_tx_clone.send(GuiEvent::FriendsLoaded {
                                                                        account: uin.clone(),
                                                                        epoch: login_epoch,
                                                                        ids: friend_ids,
                                                                    });
                                                                }
                                                            }
                                                        }
                                                        if let Ok(groups) =
                                                            crate::chat::get_groups(&s).await
                                                        {
                                                            for gt in groups {
                                                                if let Some(ex) = list
                                                                    .iter_mut()
                                                                    .find(|t| t.id == gt.id)
                                                                {
                                                                    if !gt.name.is_empty() {
                                                                        ex.name = gt.name;
                                                                    }
                                                                    if crate::chat::should_replace_avatar(
                                                                        ex.avatar.as_deref(),
                                                                        gt.avatar.as_deref(),
                                                                    ) {
                                                                        ex.avatar = gt.avatar;
                                                                    }
                                                                    ex.presentation.posting_restricted = gt.presentation.posting_restricted;
                                                                    ex.is_group = true;
                                                                } else {
                                                                    list.push(gt);
                                                                }
                                                            }
                                                        }
                                                        let db_path = crate::store::db_path_for_account(&uin);
                                                        crate::store::load_history_into_threads(
                                                            &db_path,
                                                            &mut list,
                                                            crate::store::MessageStore::PRELOAD_MSGS,
                                                        );
                                                        {
                                                            let mut ps = poll_clone.lock().await;
                                                            let _ = crate::chat::poll_new_messages(
                                                                &s, &mut ps, &mut list,
                                                            )
                                                            .await;
                                                        }
                                                        sync_mute_snapshot_for_session(
                                                            &s,
                                                            &mut list,
                                                            &gui_tx_clone,
                                                        )
                                                        .await;
                                                        if let Ok(pinned_resp) = crate::chat::get_pinned(&s).await {
                                                            if let Some(pids) = crate::chat::parse_pinned_conversations_checked(&pinned_resp) {
                                                                crate::chat::apply_pinned_threads(&mut list, &pids);
                                                                if session_matches_activation(&s, &uin, login_epoch) {
                                                                    let _ = gui_tx_clone.send(GuiEvent::PinnedSnapshotSynced {
                                                                        account: uin.clone(),
                                                                        epoch: login_epoch,
                                                                        pinned_ids: pids,
                                                                    });
                                                                }
                                                            }
                                                        }
                                                        spawn_archived_chat_sync_for_session(
                                                            &s,
                                                            &gui_tx_clone,
                                                            &ctx_clone,
                                                        );
                                                        let sync_snapshot = list.clone();
                                                        if session_matches_activation(&s, &uin, login_epoch) {
                                                            let _ = gui_tx_clone
                                                                .send(GuiEvent::ThreadsUpdated {
                                                                    account: uin.clone(),
                                                                    epoch: login_epoch,
                                                                    threads: list,
                                                                });
                                                            ctx_clone.request_repaint();

                                                            // Automatically sync Cloud/Group messages upon login without spamming phone prompt (#73)
                                                            if let Some(wtx) = WORKER_TX.get() {
                                                                let _ = wtx.send(
                                                                    WorkerCmd::SyncPhoneMessages {
                                                                        threads: sync_snapshot,
                                                                        send_phone_prompt: false,
                                                                    },
                                                                );
                                                            }
                                                        }

                                                        let s_kw = s.clone();
                                                        let tx_kw = gui_tx_clone.clone();
                                                        let ctx_kw = ctx_clone.clone();
                                                        tokio::spawn(async move {
                                                            if let Ok(kws) = crate::chat::fetch_sticker_suggest_keywords(&s_kw).await {
                                                                if !kws.is_empty() {
                                                                    let _ = tx_kw.send(GuiEvent::StickerSuggestKeywordsLoaded(kws));
                                                                    ctx_kw.request_repaint();
                                                                }
                                                            }
                                                        });
                                                    }
                                                    Err(e) => {
                                                        let _ = gui_tx_clone.send(GuiEvent::QrFailed(
                                                            format!("Xác nhận đăng nhập QR thất bại: {e}"),
                                                        ));
                                                        ctx_clone.request_repaint();
                                                    }
                                                }
                                            }
                                            Err(e) => {
                                                let _ = gui_tx_clone.send(GuiEvent::QrFailed(
                                                    format!("Quét QR thất bại hoặc hết hạn: {e}"),
                                                ));
                                                ctx_clone.request_repaint();
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        let err_str = e.to_string();
                                        if let Some(secs) = crate::qr::parse_rate_limit_wait_secs(&err_str) {
                                            set_qr_cooldown(secs);
                                        }
                                        let _ = gui_tx_clone
                                            .send(GuiEvent::QrFailed(err_str));
                                        ctx_clone.request_repaint();
                                    }
                                }
                            });
                            current_qr_task = Some(handle);
                        }
                        WorkerCmd::SendSeen { target } => {
                            let session_clone = session.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let _ = crate::chat::send_seen_v2_target(&s, &target).await;
                            });
                        }
                        WorkerCmd::SyncHistory { threads } => {
                            use std::sync::atomic::Ordering;
                            if crate::history_sync::RUNNING.swap(true, Ordering::SeqCst) {
                                continue;
                            }
                            crate::history_sync::CANCEL.store(false, Ordering::Relaxed);
                            let sync_epoch = crate::account_manager::account_epoch();
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let uin = s
                                    .login
                                    .as_ref()
                                    .map(|l| l.uin.as_str())
                                    .unwrap_or_default()
                                    .to_string();
                                if !session_matches_activation(&s, &uin, sync_epoch) {
                                    crate::history_sync::RUNNING.store(false, Ordering::SeqCst);
                                    return;
                                }
                                let total = threads.len();
                                let mut added = 0;
                                let mut errors = Vec::new();
                                let mut synced_threads = Vec::with_capacity(total);
                                for (i, (id, name, is_group)) in threads.into_iter().enumerate() {
                                    if crate::history_sync::CANCEL.load(Ordering::Relaxed) {
                                        break;
                                    }
                                    let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(format!(
                                        "Đang đồng bộ {}/{total} · {name}",
                                        i + 1
                                    )));
                                    ctx_clone.request_repaint();
                                    let mut t = Thread {
                                        id,
                                        name,
                                        preview: String::new(),
                                        time: String::new(),
                                        avatar: None,
                                        is_group,
                                        messages: Vec::new(),
                                        ..Default::default()
                                    };
                                    match crate::history_sync::sync_thread(&s, &mut t).await {
                                        Ok(n) => {
                                            added += n;
                                            if !t.messages.is_empty() {
                                                synced_threads.push(t);
                                            }
                                        }
                                        Err(e) => errors.push(format!("{}: {e}", t.name)),
                                    }
                                }
                                let uin_cache = uin.clone();
                                if let Ok(updated_threads) = tokio::task::spawn_blocking(move || {
                                    crate::chat::with_account_storage_lock(|| {
                                        let mut updated_threads =
                                            load_hydrated_threads_for_account(
                                                &uin_cache,
                                                crate::store::MessageStore::PRELOAD_MSGS,
                                            );
                                        for synced in synced_threads {
                                            if let Some(existing) =
                                                updated_threads.iter_mut().find(|x| x.id == synced.id)
                                            {
                                                crate::chat::merge_thread_into(existing, synced, false);
                                            } else {
                                                updated_threads.push(synced);
                                            }
                                        }
                                        crate::chat::save_threads_cache_for(&uin_cache, &updated_threads);
                                        updated_threads
                                    })
                                })
                                .await
                                {
                                    if session_matches_activation(&s, &uin, sync_epoch) {
                                        let _ = gui_tx_clone.send(GuiEvent::ThreadsUpdated {
                                            account: uin.clone(),
                                            epoch: sync_epoch,
                                            threads: updated_threads,
                                        });
                                    }
                                }
                                if session_matches_activation(&s, &uin, sync_epoch) {
                                    let _ = gui_tx_clone.send(GuiEvent::SyncFinished {
                                        added,
                                        errors,
                                        cancelled: crate::history_sync::CANCEL.load(Ordering::Relaxed),
                                    });
                                    ctx_clone.request_repaint();
                                }
                                crate::history_sync::RUNNING.store(false, Ordering::SeqCst);
                            });
                        }
                        WorkerCmd::SyncPhoneMessages {
                            mut threads,
                            send_phone_prompt,
                        } => {
                            use std::sync::atomic::Ordering;
                            let origin_epoch = crate::account_manager::account_epoch();
                            let run_token = match crate::history_sync::try_begin_phone_sync(
                                origin_epoch,
                                send_phone_prompt,
                            ) {
                                crate::history_sync::BeginPhoneSyncOutcome::Started(token) => token,
                                crate::history_sync::BeginPhoneSyncOutcome::Busy { is_manual } => {
                                    if send_phone_prompt && !is_manual {
                                        crate::history_sync::PHONE_SYNC_CANCEL
                                            .store(true, Ordering::SeqCst);
                                        let origin_uin = crate::account_manager::active_uin();
                                        let _ = gui_tx.send(GuiEvent::PhoneSyncProgress {
                                            uin: origin_uin.clone(),
                                            progress: 0.04,
                                            status: "📲 Đang chuyển sang gửi yêu cầu đồng bộ tới điện thoại…"
                                                .into(),
                                        });
                                        wake_ctx.request_repaint();
                                        let wtx_opt = WORKER_TX.get().cloned();
                                        tokio::spawn(async move {
                                            for _ in 0..30 {
                                                if crate::account_manager::active_uin()
                                                    != origin_uin
                                                    || crate::account_manager::account_epoch()
                                                        != origin_epoch
                                                {
                                                    return;
                                                }
                                                if !crate::history_sync::PHONE_SYNC_RUNNING
                                                    .load(Ordering::SeqCst)
                                                {
                                                    break;
                                                }
                                                tokio::time::sleep(Duration::from_millis(100)).await;
                                            }
                                            if crate::account_manager::active_uin() != origin_uin
                                                || crate::account_manager::account_epoch()
                                                    != origin_epoch
                                            {
                                                return;
                                            }
                                            if let Some(wtx) = wtx_opt {
                                                let _ = wtx.send(WorkerCmd::SyncPhoneMessages {
                                                    threads,
                                                    send_phone_prompt: true,
                                                });
                                            }
                                        });
                                        continue;
                                    }
                                    let _ = gui_tx.send(GuiEvent::StatusUpdate(
                                        "⚠️ Tiến trình đồng bộ tin nhắn đang chạy, vui lòng chờ trong giây lát…".into(),
                                    ));
                                    wake_ctx.request_repaint();
                                    continue;
                                }
                                crate::history_sync::BeginPhoneSyncOutcome::StaleEpoch => {
                                    continue;
                                }
                            };
                            let session_clone = session.clone();
                            let poll_clone = poll_state.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            // Background login auto-sync runs silently; only user-prompted syncs
                            // stream progress to the UI (avoids the annoying startup spinner).
                            let manual_sync = send_phone_prompt;
                            tokio::spawn(async move {
                                struct PhoneSyncRunGuard(
                                    Option<crate::history_sync::PhoneSyncRunToken>,
                                );
                                impl Drop for PhoneSyncRunGuard {
                                    fn drop(&mut self) {
                                        if let Some(token) = self.0.take() {
                                            crate::history_sync::finish_phone_sync(token);
                                        }
                                    }
                                }
                                let _run_guard = PhoneSyncRunGuard(Some(run_token));
                                let s = session_clone.lock().await.clone();
                                let sync_uin = s
                                    .login
                                    .as_ref()
                                    .map(|l| l.uin.clone())
                                    .unwrap_or_default();
                                let s_prog = s.clone();
                                let sync_uin_prog = sync_uin.clone();
                                let gui_tx_prog = gui_tx_clone.clone();
                                let ctx_prog = ctx_clone.clone();
                                let res = crate::history_sync::sync_phone_messages_with_report(
                                    &s,
                                    &poll_clone,
                                    &mut threads,
                                    send_phone_prompt,
                                    move |progress, status| {
                                        if manual_sync
                                            && session_matches_active(&s_prog)
                                            && crate::account_manager::account_epoch()
                                                == origin_epoch
                                        {
                                            let _ = gui_tx_prog.send(GuiEvent::PhoneSyncProgress {
                                                uin: sync_uin_prog.clone(),
                                                progress,
                                                status,
                                            });
                                            ctx_prog.request_repaint();
                                        }
                                    },
                                )
                                .await;
                                let cancelled = crate::history_sync::PHONE_SYNC_CANCEL
                                    .load(Ordering::Relaxed);
                                let phone_error = crate::history_sync::last_phone_sync_error();
                                if session_matches_active(&s)
                                    && crate::account_manager::account_epoch() == origin_epoch
                                {
                                    match res {
                                        Ok(report) => {
                                            let _ = gui_tx_clone.send(GuiEvent::PhoneSyncFinished {
                                                uin: sync_uin.clone(),
                                                threads,
                                                protocol: report.protocol,
                                                added: report.added,
                                                phone_added: report.phone_added,
                                                cloud_added: report.cloud_added,
                                                active_threads: report.active_threads,
                                                conversations_discovered: report
                                                    .conversations_discovered,
                                                cancelled,
                                                failure_reason: report.failure_reason,
                                                error: report.error,
                                                phone_error,
                                                warnings: report.warnings,
                                            });
                                        }
                                        Err(e) => {
                                            let _ = gui_tx_clone.send(GuiEvent::PhoneSyncFinished {
                                                uin: sync_uin,
                                                threads,
                                                protocol:
                                                    crate::history_sync::PhoneSyncProtocol::CloudOnly,
                                                added: 0,
                                                phone_added: 0,
                                                cloud_added: 0,
                                                active_threads: 0,
                                                conversations_discovered: 0,
                                                cancelled,
                                                failure_reason: None,
                                                error: Some(e.to_string()),
                                                phone_error,
                                                warnings: Vec::new(),
                                            });
                                        }
                                    }
                                    ctx_clone.request_repaint();
                                }
                            });
                        }
                        WorkerCmd::DeleteForMe {
                            to_id,
                            is_group,
                            msg,
                        } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let is_restored = msg.is_restored();
                                let restored_without_server_id =
                                    is_restored && msg.action_message_id().is_err();
                                let local_only = if is_restored {
                                    restored_without_server_id
                                } else {
                                    msg.id.is_empty()
                                        || msg.id.starts_with("out_")
                                        || msg.id.starts_with("local_")
                                };
                                if restored_without_server_id && !session_matches_active(&s) {
                                    return;
                                }
                                let res: anyhow::Result<serde_json::Value> = if local_only {
                                    Ok(serde_json::json!({}))
                                } else {
                                    crate::chat::delete_message_for_me(&s, &to_id, is_group, &msg)
                                        .await
                                };
                                match res {
                                    Ok(resp) if resp_error_code(&resp).is_none() => {
                                        let uin = s.login.as_ref().map(|l| l.uin.as_str()).unwrap_or_default();
                                        let db_path = crate::store::db_path_for_account(uin);
                                        let (tid, mid, ts) =
                                            (to_id.clone(), msg.storage_message_id().to_owned(), msg.ts);
                                        let deleted = tokio::task::spawn_blocking(move || {
                                            anyhow::ensure!(
                                                !restored_without_server_id || !mid.trim().is_empty(),
                                                "Thiếu mã cục bộ của tin nhắn đã khôi phục"
                                            );
                                            let mut store = crate::store::MessageStore::open(&db_path)?;
                                            store.delete_message(&tid, &mid, ts)
                                        })
                                        .await;
                                        if session_matches_active(&s) {
                                            let event = if restored_without_server_id && !matches!(deleted, Ok(Ok(()))) {
                                                GuiEvent::StatusUpdate("Không thể xóa tin nhắn đã khôi phục khỏi dữ liệu cục bộ".into())
                                            } else {
                                                GuiEvent::MessageDeleted {
                                                    thread_id: to_id,
                                                    msg_id: if restored_without_server_id || msg.id.is_empty() {
                                                        msg.storage_message_id().to_owned()
                                                    } else {
                                                        msg.id
                                                    },
                                                    ts: msg.ts,
                                                }
                                            };
                                            let _ = gui_tx_clone.send(event);
                                        }
                                    }
                                    Ok(resp) => {
                                        let err_s = format!(
                                            "server error {}",
                                            resp_error_code(&resp).unwrap_or(0)
                                        );
                                        crate::logger::log_error("gui::delete", &err_s);
                                        let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(format!(
                                            "Xóa tin nhắn thất bại: {err_s}"
                                        )));
                                    }
                                    Err(e) => {
                                        crate::logger::log_error("gui::delete", &e.to_string());
                                        let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(format!(
                                            "Xóa tin nhắn thất bại: {e}"
                                        )));
                                    }
                                }
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::LoadGroupHistory {
                            group_id,
                            is_group,
                            have,
                            user_initiated,
                        } => {
                            let poll_epoch = crate::account_manager::account_epoch();
                            let admission_wipe_gen =
                                history_wipe_gen.load(std::sync::atomic::Ordering::SeqCst);
                            let inflight_key =
                                (poll_epoch, admission_wipe_gen, group_id.clone());
                            let initial_req = HistoryLoadRequest {
                                is_group,
                                have,
                                user_initiated,
                            };
                            let owner_id = history_load_seq
                                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            {
                                let mut map = history_load_inflight
                                    .lock()
                                    .unwrap_or_else(|e| e.into_inner());
                                if let Some(entry) = map.get_mut(&inflight_key) {
                                    if user_initiated {
                                        entry.followup_explicit = Some(initial_req);
                                    } else {
                                        entry.followup_refresh = Some(initial_req);
                                    }
                                    continue;
                                }
                                map.insert(
                                    inflight_key.clone(),
                                    HistoryLoadInflightEntry {
                                        owner_id,
                                        followup_explicit: None,
                                        followup_refresh: None,
                                    },
                                );
                            }
                            struct HistoryLoadInflightGuard {
                                map: std::sync::Arc<
                                    std::sync::Mutex<
                                        std::collections::HashMap<
                                            (u64, u64, String),
                                            HistoryLoadInflightEntry,
                                        >,
                                    >,
                                >,
                                key: (u64, u64, String),
                                owner_id: u64,
                            }
                            impl Drop for HistoryLoadInflightGuard {
                                fn drop(&mut self) {
                                    let mut map = self
                                        .map
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner());
                                    if map
                                        .get(&self.key)
                                        .is_some_and(|entry| entry.owner_id == self.owner_id)
                                    {
                                        map.remove(&self.key);
                                    }
                                }
                            }
                            let inflight_guard = HistoryLoadInflightGuard {
                                map: std::sync::Arc::clone(&history_load_inflight),
                                key: inflight_key.clone(),
                                owner_id,
                            };
                            let inflight_map_clone = std::sync::Arc::clone(&history_load_inflight);
                            let db_window_map_clone = std::sync::Arc::clone(&history_db_min_window);
                            let cloud_resume_map_clone =
                                std::sync::Arc::clone(&history_cloud_resume);
                            let pending_persist_map_clone =
                                std::sync::Arc::clone(&history_pending_persist);
                            let wipe_gen_clone = std::sync::Arc::clone(&history_wipe_gen);
                            let wipe_gate_clone = std::sync::Arc::clone(&history_wipe_gate);
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let _inflight_guard = inflight_guard;
                                let mut current_req = initial_req;
                                let mut delivered_count = current_req.have;
                                loop {
                                    let mut performed_open_refresh = false;
                                    let s = session_clone.lock().await.clone();
                                    let account_still_active = s.login.is_some()
                                        && session_matches_active(&s)
                                        && crate::account_manager::account_epoch() == poll_epoch
                                        && wipe_gen_clone.load(std::sync::atomic::Ordering::SeqCst)
                                            == admission_wipe_gen;
                                    if account_still_active {
                                        let is_send2me = s
                                            .login
                                            .as_ref()
                                            .map(|l| {
                                                !l.send2me_id.is_empty()
                                                    && l.send2me_id == group_id
                                            })
                                            .unwrap_or(false);
                                        let uin = s
                                            .login
                                            .as_ref()
                                            .map(|l| l.uin.clone())
                                            .unwrap_or_default();
                                        let db_path = crate::store::db_path_for_account(&uin);
                                        let min_window = db_window_map_clone
                                            .lock()
                                            .unwrap_or_else(|e| e.into_inner())
                                            .get(&inflight_key)
                                            .copied()
                                            .unwrap_or(0);
                                        let load_limit =
                                            crate::history_sync::compute_local_db_window(
                                                current_req.have,
                                                min_window,
                                            );
                                        let gid_db = group_id.clone();
                                        let db_path_read = db_path.clone();
                                        let req_is_group = current_req.is_group;
                                        let db_join = tokio::task::spawn_blocking(move || {
                                            let mut thread = Thread {
                                                presentation: Default::default(),
                                                unread: Default::default(),
                                                id: gid_db.clone(),
                                                name: String::new(),
                                                preview: String::new(),
                                                time: String::new(),
                                                avatar: None,
                                                is_group: req_is_group && !is_send2me,
                                                messages: Vec::new(),
                                                vanish: None,
                                            };
                                            let store =
                                                crate::store::MessageStore::open(&db_path_read)
                                                    .map_err(|e| e.to_string())?;
                                            let raw_rows = store
                                                .hydrate_single_thread(&mut thread, load_limit)
                                                .map_err(|e| e.to_string())?;
                                            let oldest = store.oldest_msg_id(&gid_db);
                                            Ok::<(Thread, usize, Option<String>), String>((
                                                thread, raw_rows, oldest,
                                            ))
                                        })
                                        .await;

                                        let mut join_failed = false;
                                        let (mut t, raw_db_rows, db_oldest, db_read_ok, local_db_err) =
                                            match db_join {
                                                Ok(Ok((thread, raw_rows, oldest))) => {
                                                    (thread, raw_rows, oldest, true, None)
                                                }
                                                Ok(Err(db_err)) => (
                                                    Thread {
                                                        id: group_id.clone(),
                                                        is_group: current_req.is_group
                                                            && !is_send2me,
                                                        ..Default::default()
                                                    },
                                                    0,
                                                    None,
                                                    false,
                                                    Some(db_err),
                                                ),
                                                Err(je) => {
                                                    join_failed = true;
                                                    let _wipe_lock = wipe_gate_clone
                                                        .lock()
                                                        .unwrap_or_else(|e| e.into_inner());
                                                    if session_matches_active(&s)
                                                        && crate::account_manager::account_epoch()
                                                            == poll_epoch
                                                        && wipe_gen_clone.load(
                                                            std::sync::atomic::Ordering::SeqCst,
                                                        ) == admission_wipe_gen
                                                    {
                                                        if current_req.user_initiated {
                                                            let _ = gui_tx_clone.send(
                                                                GuiEvent::HistoryStatusUpdate {
                                                                    text: format!(
                                                                        "⚠️ Không thể đọc lịch sử trên máy ({je}) — bấm lại để thử lại"
                                                                    ),
                                                                    account_uin: uin.clone(),
                                                                },
                                                            );
                                                        }
                                                        let _ = gui_tx_clone.send(
                                                            GuiEvent::HistoryLoadFinished {
                                                                thread_id: group_id.clone(),
                                                                account_uin: uin.clone(),
                                                                completed: false,
                                                            },
                                                        );
                                                        ctx_clone.request_repaint();
                                                    }
                                                    (
                                                        Thread::default(),
                                                        0,
                                                        None,
                                                        false,
                                                        Some(je.to_string()),
                                                    )
                                                }
                                            };

                                        if !join_failed {
                                            let pending_unsaved = pending_persist_map_clone
                                                .lock()
                                                .unwrap_or_else(|e| e.into_inner())
                                                .get(&inflight_key)
                                                .cloned();
                                            let has_pending_unsaved = pending_unsaved.is_some();
                                            if let Some(pending_t) = pending_unsaved {
                                                crate::chat::merge_thread_into(
                                                    &mut t, pending_t, false,
                                                );
                                            }
                                            let loaded_from_db = t.messages.len();
                                            let persisted_fp = |msgs: &[crate::chat::ChatMessage]| -> Vec<(String, String, String, String, String, i64, bool, String)> {
                                                msgs.iter()
                                                    .map(|m| {
                                                        let sm = crate::store::StoredMessage::from(m);
                                                        (
                                                            sm.msg_id,
                                                            sm.sender_id,
                                                            sm.sender_name,
                                                            sm.text,
                                                            sm.msg_type,
                                                            sm.ts,
                                                            sm.is_outgoing,
                                                            sm.raw_json,
                                                        )
                                                    })
                                                    .collect()
                                            };
                                            let before_remote_fp = persisted_fp(&t.messages);
                                            let mut api_error: Option<String> = None;
                                            let mut server_exhausted = false;
                                            let mut hit_page_cap_with_more = false;
                                            let mut ran_older_walk = false;
                                            let mut older_walk_changed = false;
                                            let mut pending_resume_checkpoint: Option<(String, bool)> =
                                                None;
                                            let is_cloud_backed =
                                                current_req.is_group || is_send2me;

                                            let cloud_open_refresh =
                                                is_cloud_backed && !current_req.user_initiated;
                                            if !is_cloud_backed
                                                && !current_req.user_initiated
                                                && db_read_ok
                                            {
                                                performed_open_refresh = true;
                                            }

                                            if loaded_from_db <= current_req.have
                                                || cloud_open_refresh
                                            {
                                                if !is_cloud_backed
                                                    && current_req.user_initiated
                                                    && loaded_from_db <= current_req.have
                                                {
                                                    let mut one_list = vec![t.clone()];
                                                    let mut any_ok = false;
                                                    let mut last_err: Option<String> = None;
                                                    match crate::chat::get_last_msgs(
                                                        &s,
                                                        std::slice::from_ref(&group_id),
                                                    )
                                                    .await
                                                    {
                                                        Ok(resp) => {
                                                            any_ok = true;
                                                            crate::chat::merge_previews_for_account(
                                                                &mut one_list,
                                                                &resp,
                                                                Some(&uin),
                                                            );
                                                        }
                                                        Err(e) => {
                                                            last_err = Some(e.to_string());
                                                        }
                                                    }
                                                    match crate::chat::get_last_msgs(&s, &[]).await
                                                    {
                                                        Ok(resp_all) => {
                                                            any_ok = true;
                                                            crate::chat::merge_previews_for_account(
                                                                &mut one_list,
                                                                &resp_all,
                                                                Some(&uin),
                                                            );
                                                        }
                                                        Err(e) => {
                                                            if last_err.is_none() {
                                                                last_err = Some(e.to_string());
                                                            }
                                                        }
                                                    }
                                                    if !any_ok {
                                                        api_error = last_err;
                                                    }
                                                    if let Some(updated) = one_list
                                                        .into_iter()
                                                        .find(|x| x.id == group_id)
                                                    {
                                                        t = updated;
                                                    }
                                                }
                                                if is_cloud_backed {
                                                    const MAX_CLOUD_PAGES: usize = 10;
                                                    let mut remaining_pages = MAX_CLOUD_PAGES;
                                                    let saved_resume = if wipe_gen_clone
                                                        .load(std::sync::atomic::Ordering::SeqCst)
                                                        == admission_wipe_gen
                                                    {
                                                        cloud_resume_map_clone
                                                            .lock()
                                                            .unwrap_or_else(|e| e.into_inner())
                                                            .get(&inflight_key)
                                                            .cloned()
                                                    } else {
                                                        None
                                                    };
                                                    let (mut cursor_id, mut is_old) =
                                                        if let Some((sc, sio)) = saved_resume {
                                                            (Some(sc), sio)
                                                        } else {
                                                            let cid = crate::history_sync::oldest_server_msg_id(
                                                                &t.messages,
                                                            )
                                                            .or_else(|| {
                                                                db_oldest.filter(|id| {
                                                                    crate::history_sync::is_server_msg_id(id)
                                                                })
                                                            });
                                                            (cid, false)
                                                        };
                                                    let had_local_cursor = cursor_id.is_some();
                                                    let mut can_walk_back = had_local_cursor
                                                        && loaded_from_db <= current_req.have;

                                                    if cursor_id.is_none() || cloud_open_refresh {
                                                        remaining_pages =
                                                            remaining_pages.saturating_sub(1);
                                                        match crate::chat::get_cloud_messages(
                                                            &s,
                                                            &group_id,
                                                            "9223372036854775808",
                                                            false,
                                                            50,
                                                        )
                                                        .await
                                                        {
                                                            Ok(cm_resp) => {
                                                                performed_open_refresh = true;
                                                                crate::chat::merge_group_history(
                                                                    &mut t, &cm_resp,
                                                                );
                                                                let (
                                                                    has_more,
                                                                    next_is_old,
                                                                    server_cursor,
                                                                ) = crate::chat::parse_cloud_page_meta(
                                                                    &cm_resp,
                                                                );
                                                                if !had_local_cursor {
                                                                    is_old = next_is_old;
                                                                    cursor_id =
                                                                        crate::history_sync::oldest_server_msg_id(
                                                                            &t.messages,
                                                                        )
                                                                        .or_else(|| {
                                                                            server_cursor.filter(|id| {
                                                                                crate::history_sync::is_server_msg_id(id)
                                                                            })
                                                                        });
                                                                    can_walk_back = has_more
                                                                        && cursor_id.is_some();
                                                                    if !has_more {
                                                                        server_exhausted = true;
                                                                    } else if cursor_id.is_none() {
                                                                        api_error = Some(
                                                                            "Con trỏ phân trang từ máy chủ không hợp lệ"
                                                                                .into(),
                                                                        );
                                                                    }
                                                                } else if !has_more
                                                                    && loaded_from_db == 0
                                                                {
                                                                    server_exhausted = true;
                                                                    can_walk_back = false;
                                                                } else if t.messages.len()
                                                                    > current_req.have
                                                                {
                                                                    can_walk_back = false;
                                                                }
                                                            }
                                                            Err(e)
                                                                if crate::chat::is_cloud_stop_retry(
                                                                    &e,
                                                                ) =>
                                                            {
                                                                performed_open_refresh = true;
                                                                if !had_local_cursor {
                                                                    server_exhausted = true;
                                                                }
                                                                can_walk_back = false;
                                                            }
                                                            Err(e) => {
                                                                api_error = Some(e.to_string());
                                                                can_walk_back = false;
                                                            }
                                                        }
                                                    }

                                                    if api_error.is_none()
                                                        && can_walk_back
                                                        && remaining_pages > 0
                                                    {
                                                        ran_older_walk = true;
                                                        let before_walk_fp =
                                                            persisted_fp(&t.messages);
                                                        let page_offset =
                                                            MAX_CLOUD_PAGES - remaining_pages;
                                                        let mut cursor = cursor_id.unwrap_or_else(
                                                            || "9223372036854775808".into(),
                                                        );
                                                        let mut walked_to_more = false;
                                                        for page in 1..=remaining_pages {
                                                            if !session_matches_active(&s)
                                                                || crate::account_manager::account_epoch()
                                                                    != poll_epoch
                                                                || wipe_gen_clone.load(
                                                                    std::sync::atomic::Ordering::SeqCst,
                                                                ) != admission_wipe_gen
                                                            {
                                                                walked_to_more = false;
                                                                break;
                                                            }
                                                            let prev_len = t.messages.len();
                                                            let cm_old =
                                                                match crate::chat::get_cloud_messages(
                                                                    &s,
                                                                    &group_id,
                                                                    &cursor,
                                                                    is_old,
                                                                    50,
                                                                )
                                                                .await
                                                                {
                                                                    Ok(resp) => resp,
                                                                    Err(e)
                                                                        if crate::chat::is_cloud_stop_retry(&e) =>
                                                                    {
                                                                        server_exhausted = true;
                                                                        walked_to_more = false;
                                                                        break;
                                                                    }
                                                                    Err(e) => {
                                                                        api_error =
                                                                            Some(e.to_string());
                                                                        walked_to_more = false;
                                                                        break;
                                                                    }
                                                                };
                                                            crate::chat::merge_group_history(
                                                                &mut t, &cm_old,
                                                            );
                                                            let new_len = t.messages.len();
                                                            {
                                                                let _wipe_lock = wipe_gate_clone
                                                                    .lock()
                                                                    .unwrap_or_else(|e| {
                                                                        e.into_inner()
                                                                    });
                                                                if session_matches_active(&s)
                                                                    && crate::account_manager::account_epoch()
                                                                        == poll_epoch
                                                                    && wipe_gen_clone.load(
                                                                        std::sync::atomic::Ordering::SeqCst,
                                                                    ) == admission_wipe_gen
                                                                {
                                                                    let display_page =
                                                                        page_offset + page;
                                                                    let _ = gui_tx_clone.send(
                                                                        GuiEvent::HistoryStatusUpdate {
                                                                            text: format!(
                                                                                "⏳ Đang đồng bộ lịch sử cũ (trang {display_page}/{MAX_CLOUD_PAGES} — {new_len} tin nhắn)…"
                                                                            ),
                                                                            account_uin: uin.clone(),
                                                                        },
                                                                    );
                                                                    ctx_clone.request_repaint();
                                                                }
                                                            }
                                                            let (
                                                                more_after,
                                                                next_is_old,
                                                                resp_cursor,
                                                            ) = crate::chat::parse_cloud_page_meta(
                                                                &cm_old,
                                                            );
                                                            let next_cursor = resp_cursor
                                                                .filter(|nc| {
                                                                    crate::history_sync::is_server_msg_id(nc)
                                                                        && nc != &cursor
                                                                })
                                                                .or_else(|| {
                                                                    crate::history_sync::oldest_server_msg_id(
                                                                        &t.messages,
                                                                    )
                                                                    .filter(|nc| nc != &cursor)
                                                                });
                                                            match crate::history_sync::next_cloud_page_action(
                                                                &cursor,
                                                                is_old,
                                                                prev_len,
                                                                new_len,
                                                                more_after,
                                                                next_is_old,
                                                                next_cursor,
                                                            ) {
                                                                crate::history_sync::CloudPageAction::SwitchToOldStorage => {
                                                                    is_old = true;
                                                                    walked_to_more = true;
                                                                }
                                                                crate::history_sync::CloudPageAction::Continue {
                                                                    next_cursor: nc,
                                                                    next_is_old: nio,
                                                                } => {
                                                                    cursor = nc;
                                                                    is_old = nio;
                                                                    walked_to_more = true;
                                                                }
                                                                crate::history_sync::CloudPageAction::Stalled => {
                                                                    api_error = Some(
                                                                        "Con trỏ phân trang từ máy chủ không tiến thêm"
                                                                            .into(),
                                                                    );
                                                                    walked_to_more = false;
                                                                    break;
                                                                }
                                                                crate::history_sync::CloudPageAction::Exhausted => {
                                                                    server_exhausted = true;
                                                                    walked_to_more = false;
                                                                    break;
                                                                }
                                                            }
                                                            tokio::time::sleep(
                                                                std::time::Duration::from_millis(
                                                                    150,
                                                                ),
                                                            )
                                                            .await;
                                                        }
                                                        older_walk_changed =
                                                            persisted_fp(&t.messages)
                                                                != before_walk_fp;
                                                        if walked_to_more {
                                                            hit_page_cap_with_more = true;
                                                            pending_resume_checkpoint =
                                                                Some((cursor, is_old));
                                                        }
                                                    }
                                                }
                                            }
                                            let mut metadata_resolved = false;
                                            if current_req.is_group
                                                && !is_send2me
                                                && (crate::chat::is_generic_thread_name(&t.name)
                                                    || t.avatar.as_deref().unwrap_or("").is_empty())
                                            {
                                                let before_name = t.name.clone();
                                                let before_avatar = t.avatar.clone();
                                                crate::chat::resolve_thread_names(
                                                    &s,
                                                    std::slice::from_mut(&mut t),
                                                )
                                                .await;
                                                metadata_resolved = t.name != before_name
                                                    || t.avatar != before_avatar;
                                            }
                                            let cnt = t.messages.len();
                                            let has_thread_payload =
                                                !t.messages.is_empty() || !t.name.is_empty();
                                            let remote_msgs_changed =
                                                persisted_fp(&t.messages) != before_remote_fp;
                                            let needs_persist = has_thread_payload
                                                && (remote_msgs_changed
                                                    || metadata_resolved
                                                    || has_pending_unsaved);
                                            if !db_read_ok && cnt <= current_req.have {
                                                api_error = api_error.or(local_db_err);
                                            }
                                            let mut persist_err: Option<String> = None;
                                            if needs_persist {
                                                let snapshot = t.clone();
                                                let db_path_write = db_path.clone();
                                                let wipe_gate_write =
                                                    std::sync::Arc::clone(&wipe_gate_clone);
                                                let wipe_gen_write =
                                                    std::sync::Arc::clone(&wipe_gen_clone);
                                                match tokio::task::spawn_blocking(move || {
                                                    let _wipe_lock = wipe_gate_write
                                                        .lock()
                                                        .unwrap_or_else(|e| e.into_inner());
                                                    if wipe_gen_write
                                                        .load(std::sync::atomic::Ordering::SeqCst)
                                                        != admission_wipe_gen
                                                    {
                                                        return Ok::<(), String>(());
                                                    }
                                                    let mut store =
                                                        crate::store::MessageStore::open(
                                                            &db_path_write,
                                                        )
                                                        .map_err(|e| e.to_string())?;
                                                    crate::store::persist_received_messages(
                                                        &mut store,
                                                        std::slice::from_ref(&snapshot),
                                                    )
                                                    .map_err(|e| e.to_string())?;
                                                    Ok::<(), String>(())
                                                })
                                                .await
                                                {
                                                    Ok(Ok(())) => {}
                                                    Ok(Err(e)) => persist_err = Some(e),
                                                    Err(e) => persist_err = Some(e.to_string()),
                                                }
                                            }
                                            let _wipe_lock = wipe_gate_clone
                                                .lock()
                                                .unwrap_or_else(|e| e.into_inner());
                                            let wipe_still_unchanged = wipe_gen_clone
                                                .load(std::sync::atomic::Ordering::SeqCst)
                                                == admission_wipe_gen;
                                            if wipe_still_unchanged {
                                                if persist_err.is_some() {
                                                    let mut pending_map = pending_persist_map_clone
                                                        .lock()
                                                        .unwrap_or_else(|e| e.into_inner());
                                                    pending_map
                                                        .insert(inflight_key.clone(), t.clone());
                                                } else {
                                                    pending_persist_map_clone
                                                        .lock()
                                                        .unwrap_or_else(|e| e.into_inner())
                                                        .remove(&inflight_key);
                                                    {
                                                        let mut win_map = db_window_map_clone
                                                            .lock()
                                                            .unwrap_or_else(|e| e.into_inner());
                                                        if db_read_ok {
                                                            if let Some(next_win) =
                                                                crate::history_sync::next_escalated_db_window(
                                                                    load_limit,
                                                                    raw_db_rows,
                                                                    cnt,
                                                                    current_req.have,
                                                                )
                                                            {
                                                                win_map.insert(
                                                                    inflight_key.clone(),
                                                                    next_win,
                                                                );
                                                            } else {
                                                                win_map.remove(&inflight_key);
                                                            }
                                                        }
                                                    }
                                                    {
                                                        let mut resume_map = cloud_resume_map_clone
                                                            .lock()
                                                            .unwrap_or_else(|e| e.into_inner());
                                                        if let Some(cp) = pending_resume_checkpoint
                                                        {
                                                            resume_map
                                                                .insert(inflight_key.clone(), cp);
                                                        } else if server_exhausted
                                                            || (ran_older_walk
                                                                && older_walk_changed)
                                                        {
                                                            resume_map.remove(&inflight_key);
                                                        }
                                                    }
                                                }
                                                if session_matches_active(&s)
                                                    && crate::account_manager::account_epoch()
                                                        == poll_epoch
                                                {
                                                    if has_thread_payload {
                                                        delivered_count = delivered_count.max(cnt);
                                                        let window_edge_ts =
                                                            crate::history_sync::history_window_edge(
                                                                // 1-1 rows have no cloud copy: never trim them.
                                                                db_read_ok
                                                                    && (current_req.is_group
                                                                        || is_send2me),
                                                                raw_db_rows,
                                                                load_limit,
                                                                &t.messages,
                                                            );
                                                        let _ = gui_tx_clone.send(
                                                            GuiEvent::HistoryThreadsLoaded {
                                                                threads: vec![t],
                                                                account_uin: uin.clone(),
                                                                epoch: poll_epoch,
                                                                user_initiated: current_req
                                                                    .user_initiated,
                                                                window_edge_ts,
                                                            },
                                                        );
                                                    }
                                                    let effective_raw_rows = if db_read_ok {
                                                        raw_db_rows
                                                    } else {
                                                        load_limit
                                                    };
                                                    let completed_ok = api_error.is_none()
                                                        && persist_err.is_none()
                                                        && db_read_ok
                                                        && !(hit_page_cap_with_more
                                                            && cnt <= current_req.have);
                                                    if let Some(err) = persist_err {
                                                        let _ = gui_tx_clone.send(
                                                            GuiEvent::HistoryStatusUpdate {
                                                                text: format!(
                                                                    "⚠️ Không thể lưu lịch sử vào máy ({err}) — bấm lại để thử lại"
                                                                ),
                                                                account_uin: uin.clone(),
                                                            },
                                                        );
                                                    } else if hit_page_cap_with_more
                                                        && cnt <= current_req.have
                                                        && api_error.is_none()
                                                    {
                                                        let _ = gui_tx_clone.send(
                                                            GuiEvent::HistoryStatusUpdate {
                                                                text: "⏳ Vẫn còn tin nhắn cũ hơn phía sau — bấm 'Tải thêm' để tiếp tục quét"
                                                                    .into(),
                                                                account_uin: uin.clone(),
                                                            },
                                                        );
                                                    } else {
                                                        match crate::history_sync::decide_history_load_outcome(
                                                            is_cloud_backed,
                                                            current_req.user_initiated,
                                                            current_req.have,
                                                            cnt,
                                                            effective_raw_rows,
                                                            load_limit,
                                                            server_exhausted,
                                                            api_error.is_some(),
                                                        ) {
                                                            crate::history_sync::HistoryLoadOutcome::LoadedMore {
                                                                added,
                                                            } => {
                                                                let _ = gui_tx_clone.send(
                                                                    GuiEvent::HistoryStatusUpdate {
                                                                        text: format!(
                                                                            "✅ Đã tải thêm {added} tin nhắn cũ ({cnt} tin trong hội thoại)"
                                                                        ),
                                                                        account_uin: uin.clone(),
                                                                    },
                                                                );
                                                            }
                                                            crate::history_sync::HistoryLoadOutcome::TransientError => {
                                                                if let Some(err) = api_error {
                                                                    let _ = gui_tx_clone.send(
                                                                        GuiEvent::HistoryStatusUpdate {
                                                                            text: format!(
                                                                                "⚠️ Không thể tải thêm tin nhắn cũ ({err}) — bấm lại để thử lại"
                                                                            ),
                                                                            account_uin: uin.clone(),
                                                                        },
                                                                    );
                                                                }
                                                            }
                                                            crate::history_sync::HistoryLoadOutcome::ReachedStart => {
                                                                let _ = gui_tx_clone.send(
                                                                    GuiEvent::HistoryReachedStart {
                                                                        thread_id: group_id.clone(),
                                                                        account_uin: uin.clone(),
                                                                    },
                                                                );
                                                            }
                                                            crate::history_sync::HistoryLoadOutcome::DirectChatLocalExhausted => {
                                                                let _ = gui_tx_clone.send(
                                                                    GuiEvent::HistoryStatusUpdate {
                                                                        text: "ℹ️ Đã hiển thị toàn bộ tin nhắn 1-1 đã lưu trên máy. Dùng 'Đồng bộ tin nhắn từ điện thoại' trong Cài đặt để lấy thêm tin cũ."
                                                                            .into(),
                                                                        account_uin: uin.clone(),
                                                                    },
                                                                );
                                                            }
                                                            crate::history_sync::HistoryLoadOutcome::Silent => {}
                                                        }
                                                    }
                                                    let _ = gui_tx_clone.send(
                                                        GuiEvent::HistoryLoadFinished {
                                                            thread_id: group_id.clone(),
                                                            account_uin: uin,
                                                            completed: completed_ok,
                                                        },
                                                    );
                                                    ctx_clone.request_repaint();
                                                }
                                            }
                                        }
                                    }
                                    // Atomic handoff: pop same-generation follow-up or remove entry under one lock.
                                    let next_req = {
                                        let mut map = inflight_map_clone
                                            .lock()
                                            .unwrap_or_else(|e| e.into_inner());
                                        let same_gen = crate::account_manager::account_epoch()
                                            == poll_epoch
                                            && wipe_gen_clone
                                                .load(std::sync::atomic::Ordering::SeqCst)
                                                == admission_wipe_gen;
                                        let followup = if same_gen {
                                            map.get_mut(&inflight_key)
                                                .filter(|e| e.owner_id == owner_id)
                                                .and_then(|entry| {
                                                    if performed_open_refresh {
                                                        entry.followup_refresh = None;
                                                    }
                                                    entry
                                                        .followup_explicit
                                                        .take()
                                                        .or_else(|| entry.followup_refresh.take())
                                                })
                                        } else {
                                            None
                                        };
                                        if followup.is_none()
                                            && map
                                                .get(&inflight_key)
                                                .is_some_and(|e| e.owner_id == owner_id)
                                        {
                                            map.remove(&inflight_key);
                                        }
                                        followup
                                    };
                                    match next_req {
                                        Some(mut req) => {
                                            req.have = req.have.max(delivered_count);
                                            current_req = req;
                                        }
                                        None => break,
                                    }
                                }
                            });
                        }
                        WorkerCmd::MarkThreadUnread {
                            thread_id,
                            is_group,
                            unread,
                        } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                match crate::chat::set_unread_mark(
                                    &s, &thread_id, is_group, unread,
                                )
                                .await
                                {
                                    Ok(resp) => {
                                        if let Some(code) = resp_error_code(&resp) {
                                            let msg = format!(
                                                "Could not update unread mark (code {code})"
                                            );
                                            crate::logger::log_error(
                                                "gui::mark_unread",
                                                &msg,
                                            );
                                            let _ = gui_tx_clone
                                                .send(GuiEvent::StatusUpdate(msg));
                                            ctx_clone.request_repaint();
                                        }
                                    }
                                    Err(err) => {
                                        let msg = format!(
                                            "Could not update unread mark: {err}"
                                        );
                                        crate::logger::log_error("gui::mark_unread", &msg);
                                        let _ = gui_tx_clone
                                            .send(GuiEvent::StatusUpdate(msg));
                                        ctx_clone.request_repaint();
                                    }
                                }
                            });
                        }
                        WorkerCmd::MuteThread {
                            thread_id,
                            is_group,
                            duration_sec,
                            mute,
                        } => {
                            bump_mute_sync_epoch();
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let action_epoch = crate::account_manager::account_epoch();
                                let action_uin = s
                                    .login
                                    .as_ref()
                                    .map(|l| l.uin.clone())
                                    .unwrap_or_default();
                                let action_now = crate::login::unix_now() as i64;
                                let set_ok = match crate::chat::set_mute_conversation(
                                    &s,
                                    &thread_id,
                                    is_group,
                                    duration_sec,
                                    mute,
                                )
                                .await
                                {
                                    Ok(resp) => {
                                        if let Some(code) = resp_error_code(&resp) {
                                            let msg = format!(
                                                "Cập nhật thông báo thất bại (mã {code})"
                                            );
                                            crate::logger::log_error("gui::mute", &msg);
                                            let _ = gui_tx_clone
                                                .send(GuiEvent::StatusUpdate(msg));
                                            ctx_clone.request_repaint();
                                            false
                                        } else {
                                            true
                                        }
                                    }
                                    Err(err) => {
                                        let msg = format!("Cập nhật thông báo thất bại: {err}");
                                        crate::logger::log_error("gui::mute", &msg);
                                        let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(msg));
                                        ctx_clone.request_repaint();
                                        false
                                    }
                                };
                                let post_write_epoch = bump_mute_sync_epoch();
                                if let Ok(mute_resp) = crate::chat::get_mute_conversations(&s).await
                                {
                                    if resp_error_code(&mute_resp).is_none()
                                        && session_matches_activation(
                                            &s, &action_uin, action_epoch,
                                        )
                                        && MUTE_SYNC_EPOCH
                                            .load(std::sync::atomic::Ordering::SeqCst)
                                            == post_write_epoch
                                    {
                                        let sync_now = crate::login::unix_now() as i64;
                                        if let Some(mut mute_map) = crate::unread::extract_mute_map(
                                            &mute_resp,
                                            sync_now,
                                        ) {
                                            if set_ok {
                                                crate::unread::reconcile_post_setmute_snapshot(
                                                    &mut mute_map,
                                                    &thread_id,
                                                    is_group,
                                                    mute,
                                                    duration_sec,
                                                    action_now,
                                                );
                                            }
                                            let _ = gui_tx_clone.send(GuiEvent::MuteSnapshotSynced {
                                                account: action_uin,
                                                epoch: action_epoch,
                                                mute_map,
                                            });
                                            ctx_clone.request_repaint();
                                        }
                                    }
                                }
                            });
                        }
                        WorkerCmd::PersistThreads {
                            uin,
                            epoch,
                            threads: threads_snapshot,
                        } => {
                            if !crate::account_manager::is_safe_uin(&uin)
                                || uin != crate::account_manager::active_uin()
                                || epoch != crate::account_manager::account_epoch()
                            {
                                continue;
                            }
                            let _ = persist_tx.send((uin, epoch, threads_snapshot));
                        }
                        WorkerCmd::PinThread {
                            thread_id,
                            is_group,
                            pin,
                        } => {
                            let session_clone = session.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let _ = crate::chat::update_pinned_conversation(
                                    &s, &thread_id, is_group, pin,
                                )
                                .await;
                            });
                        }
                        WorkerCmd::SearchByPhone { phone } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let event = match crate::chat::find_user_by_phone(&s, &phone).await {
                                    Ok(r) => GuiEvent::UserLookupFinished {
                                        user_id: r.user_id.clone(),
                                        display_name: r.display_name.clone(),
                                        avatar: r.avatar.clone(),
                                        message: format!(
                                            "Found {} · {:?} · ID {}",
                                            r.display_name, r.friendship, r.user_id
                                        ),
                                        friendship: Some(r.friendship),
                                    },
                                    Err(err) => GuiEvent::StatusUpdate(format!(
                                        "Phone search failed: {err}"
                                    )),
                                };
                                let _ = gui_tx_clone.send(event);
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::SearchByOa { oa_id } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let event = match crate::chat::find_oa_by_id(&s, &oa_id).await {
                                    Ok(r) => {
                                        let kind = match r.is_oa {
                                            Some(true) => "Official Account",
                                            Some(false) => "User account (not an OA)",
                                            None => "Unknown type",
                                        };
                                        GuiEvent::UserLookupFinished {
                                            user_id: r.oa_id.clone(),
                                            display_name: r.display_name.clone(),
                                            avatar: r.avatar.clone(),
                                            message: format!(
                                                "Found {} · {kind} · OA ID {}",
                                                r.display_name, r.oa_id
                                            ),
                                            friendship: None,
                                        }
                                    }
                                    Err(err) => GuiEvent::StatusUpdate(format!(
                                        "OA search failed: {err}"
                                    )),
                                };
                                let _ = gui_tx_clone.send(event);
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::CheckFriendship { user_id } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let event =
                                    match crate::chat::check_friendship_status(&s, &user_id).await {
                                        Ok(status) => GuiEvent::FriendshipStatusLoaded {
                                            user_id: user_id.clone(),
                                            status,
                                        },
                                        Err(err) => GuiEvent::StatusUpdate(format!(
                                            "Could not check friendship status: {err}"
                                        )),
                                    };
                                let _ = gui_tx_clone.send(event);
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::LoadFriendRequests { candidate_ids } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let mut entries =
                                    crate::chat::get_friend_request_list(&s, true)
                                        .await
                                        .unwrap_or_default();
                                let outgoing =
                                    crate::chat::get_friend_request_list(&s, false)
                                        .await
                                        .unwrap_or_default();
                                entries.extend(outgoing);
                                // Proven fallback for incoming requests tied to an
                                // existing conversation: batch reqstatus checks.
                                let mut statuses = Vec::new();
                                for uid in candidate_ids.iter().take(30) {
                                    if let Ok(st) =
                                        crate::chat::check_friendship_status(&s, uid).await
                                    {
                                        statuses.push((uid.clone(), st));
                                    }
                                }
                                let _ = gui_tx_clone.send(GuiEvent::FriendRequestsLoaded {
                                    entries,
                                    statuses,
                                });
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::FriendRequest {
                            action,
                            user_id,
                            msg,
                        } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let event = match friend_request_action(&s, action, &user_id, &msg).await {
                                    Ok(status) => GuiEvent::FriendRequestFinished {
                                        user_id: user_id.clone(),
                                        status: Some(status),
                                        message: friend_request_done_message(action),
                                        is_error: false,
                                    },
                                    Err(err) => GuiEvent::FriendRequestFinished {
                                        user_id: user_id.clone(),
                                        status: None,
                                        message: format!("Friend request failed: {err}"),
                                        is_error: true,
                                    },
                                };
                                let _ = gui_tx_clone.send(event);
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::OpenAttachmentFile {
                            url,
                            file_name,
                            download_dir,
                        } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let clean = crate::chat::resolve_attachment_file_name(
                                    Some(&file_name),
                                    &file_name,
                                    &url,
                                );
                                let dir = match crate::storage_manager::ensure_writable_download_dir(&download_dir) {
                                    Ok(dir) => dir,
                                    Err(err) => {
                                        let _ = gui_tx_clone.send(GuiEvent::FileOpenFinished {
                                            file_name: clean,
                                            error: err,
                                        });
                                        ctx_clone.request_repaint();
                                        return;
                                    }
                                };

                                let mut failure = String::new();
                                let mut saved_name = clean.clone();
                                let mut saved_path: Option<std::path::PathBuf> = None;
                                let client = { session_clone.lock().await.clone().http };
                                match client
                                    .get(&url)
                                    .timeout(Duration::from_secs(30))
                                    .header("Referer", crate::endpoints::CHAT_REFERER)
                                    .send()
                                    .await
                                {
                                    Ok(mut resp) if resp.status().is_success() => {
                                        let mut bytes = Vec::new();
                                        let mut too_large = false;
                                        let mut read_err = false;
                                        loop {
                                            match resp.chunk().await {
                                                Ok(Some(chunk)) => {
                                                    if bytes.len().saturating_add(chunk.len()) > 256 * 1024 * 1024 {
                                                        too_large = true;
                                                        break;
                                                    }
                                                    bytes.extend_from_slice(&chunk);
                                                }
                                                Ok(None) => break,
                                                Err(_) => {
                                                    read_err = true;
                                                    break;
                                                }
                                            }
                                        }
                                        if too_large {
                                            failure = "Tệp quá lớn để mở (tối đa 256 MB)".into();
                                        } else if read_err || bytes.is_empty() {
                                            failure = "Không tải được tệp đính kèm".into();
                                        } else {
                                            let dir_w = dir.clone();
                                            let name_w = clean.clone();
                                            let write_res = tokio::task::spawn_blocking(move || {
                                                crate::storage_manager::write_unique_file_atomic(
                                                    &dir_w, &name_w, &bytes,
                                                )
                                            })
                                            .await
                                            .unwrap_or_else(|_| Err("Không lưu được tệp đính kèm".into()));
                                            match write_res {
                                                Ok((final_name, path)) => {
                                                    saved_name = final_name;
                                                    saved_path = Some(std::path::PathBuf::from(path));
                                                }
                                                Err(err) => failure = err,
                                            }
                                        }
                                    }
                                    Ok(_) => failure = "Không tải được tệp đính kèm".into(),
                                    Err(_) => failure = "Không tải được tệp đính kèm".into(),
                                }

                                if failure.is_empty() {
                                    if let Some(path_open) = saved_path {
                                        let opened = tokio::task::spawn_blocking(move || {
                                            crate::audio::open_file_in_os_default(&path_open)
                                        })
                                        .await
                                        .unwrap_or(false);
                                        if !opened {
                                            failure = "Không mở được tệp bằng ứng dụng mặc định".into();
                                        }
                                    }
                                }
                                let _ = gui_tx_clone.send(GuiEvent::FileOpenFinished {
                                    file_name: saved_name,
                                    error: failure,
                                });
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::PlayVoice {
                            url,
                            file_name,
                            msg_id,
                        } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let clean = crate::chat::resolve_attachment_file_name(
                                    Some(&file_name),
                                    &file_name,
                                    &url,
                                );
                                let safe_clean: String = clean
                                    .chars()
                                    .map(|c| match c {
                                        '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                                        c if c.is_control() => '_',
                                        c => c,
                                    })
                                    .collect();
                                let safe_msg_id: String = msg_id
                                    .chars()
                                    .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
                                    .collect();
                                let uin = crate::account_manager::active_uin();
                                let mut path = crate::storage_manager::ensure_media_category_dir(
                                    &uin,
                                    crate::storage_manager::MediaCategory::Voices,
                                );
                                let safe_name = if safe_clean.is_empty() {
                                    format!("voice_{safe_msg_id}.m4a")
                                } else {
                                    format!("voice_{safe_msg_id}_{safe_clean}")
                                };
                                path.push(safe_name);

                                let path_meta = path.clone();
                                let cached_ok = tokio::task::spawn_blocking(move || {
                                    std::fs::metadata(&path_meta)
                                        .is_ok_and(|m| m.len() > 0 && m.len() <= 16 * 1024 * 1024)
                                })
                                .await
                                .unwrap_or(false);
                                if !cached_ok {
                                    let client = { session_clone.lock().await.clone().http };
                                    let bytes_opt = match client
                                        .get(&url)
                                        .timeout(std::time::Duration::from_secs(20))
                                        .header("Referer", crate::endpoints::CHAT_REFERER)
                                        .send()
                                        .await
                                    {
                                        Ok(resp) if resp.status().is_success() => {
                                            resp.bytes().await.ok().map(|b| b.to_vec())
                                        }
                                        _ => None,
                                    };
                                    let Some(bytes) = bytes_opt else {
                                        let _ = gui_tx_clone.send(GuiEvent::VoicePlaybackFailed {
                                            msg_id,
                                            error: "Không tải được tệp tin nhắn thoại".into(),
                                        });
                                        ctx_clone.request_repaint();
                                        return;
                                    };
                                    if bytes.is_empty() || bytes.len() > 16 * 1024 * 1024 {
                                        let _ = gui_tx_clone.send(GuiEvent::VoicePlaybackFailed {
                                            msg_id,
                                            error: "Tệp tin nhắn thoại rỗng hoặc quá lớn".into(),
                                        });
                                        ctx_clone.request_repaint();
                                        return;
                                    }
                                    let path_w = path.clone();
                                    let write_ok = tokio::task::spawn_blocking(move || {
                                        std::fs::write(&path_w, &bytes).is_ok()
                                    })
                                    .await
                                    .unwrap_or(false);
                                    if !write_ok {
                                        let _ = gui_tx_clone.send(GuiEvent::VoicePlaybackFailed {
                                            msg_id,
                                            error: "Không lưu được tệp tin nhắn thoại".into(),
                                        });
                                        ctx_clone.request_repaint();
                                        return;
                                    }
                                }

                                let path_c = path.clone();
                                let msg_id_c = msg_id.clone();
                                let play_res = tokio::task::spawn_blocking(move || {
                                    match crate::audio::VoicePlaybackHandle::start_file(
                                        msg_id_c,
                                        &path_c,
                                    ) {
                                        Ok(handle) => Ok(handle),
                                        Err(_) => {
                                            crate::audio::open_file_in_os_default(&path_c);
                                            Err(())
                                        }
                                    }
                                })
                                .await;
                                match play_res {
                                    Ok(Ok(handle)) => {
                                        let _ = gui_tx_clone.send(GuiEvent::VoicePlaybackStarted {
                                            handle,
                                        });
                                    }
                                    Ok(Err(())) => {
                                        let _ = gui_tx_clone.send(GuiEvent::VoicePlaybackFallback {
                                            msg_id,
                                            notice: "Đang phát bằng trình phát mặc định của hệ thống"
                                                .into(),
                                        });
                                    }
                                    Err(_) => {
                                        let _ = gui_tx_clone.send(GuiEvent::VoicePlaybackFailed {
                                            msg_id,
                                            error: "Không phát được tin nhắn thoại".into(),
                                        });
                                    }
                                }
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::React {
                            to_id,
                            is_group,
                            msg,
                            reaction,
                        } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let res = crate::chat::send_reaction(
                                    &s, &to_id, is_group, &msg, &reaction,
                                )
                                .await;
                                match res {
                                    Ok(resp) if resp_error_code(&resp).is_none() => {
                                        let _ = gui_tx_clone.send(GuiEvent::Reacted {
                                            thread_id: to_id,
                                            msg_id: msg.id.clone(),
                                            ts: msg.ts,
                                            reaction,
                                        });
                                    }
                                    Ok(resp) => {
                                        let err_s = format!(
                                            "server error {}",
                                            resp_error_code(&resp).unwrap_or(0)
                                        );
                                        crate::logger::log_error("gui::react", &err_s);
                                        let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(format!(
                                            "Thả cảm xúc thất bại: {err_s}"
                                        )));
                                    }
                                    Err(e) => {
                                        crate::logger::log_error("gui::react", &e.to_string());
                                        let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(format!(
                                            "Thả cảm xúc thất bại: {e}"
                                        )));
                                    }
                                }
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::SendAttachments {
                            to_id,
                            is_group,
                            paths,
                            caption,
                            original_hd,
                        } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let paths = super::attachments::album_send_order(paths);
                                let total = paths.len();
                                // Two or more still photos go out as one album; GIFs, videos
                                // and files are sent standalone (same split as Zalo Web).
                                let album_slots = super::attachments::plan_album_slots(&paths);
                                // Only photo sends carry a description; for a queue without
                                // photos the caption goes out as its own text message.
                                let caption_idx = paths.iter().position(|p| {
                                    super::attachments::is_image_path(p)
                                        || super::attachments::is_video_path(p)
                                });
                                let album_id = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map(|d| d.as_millis())
                                    .unwrap_or(0)
                                    .to_string();
                                // Sequential on purpose: concurrent uploads reorder the
                                // resulting messages in the conversation.
                                for (idx, path) in paths.into_iter().enumerate() {
                                    let fname = path
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .unwrap_or("tập tin")
                                        .to_string();
                                    let progress = if total > 1 {
                                        format!(" ({}/{total})", idx + 1)
                                    } else {
                                        String::new()
                                    };
                                    let _ = gui_tx_clone.send(GuiEvent::StatusUpdate(format!(
                                        "⏳ Đang tải lên và gửi '{fname}'{progress}…"
                                    )));
                                    ctx_clone.request_repaint();

                                    let item_caption =
                                        if Some(idx) == caption_idx { caption.as_str() } else { "" };
                                    let s = session_clone.lock().await.clone();
                                    let layout = album_slots[idx].map(|(slot, of)| {
                                        crate::chat::MediaGroupLayout::new(album_id.clone(), slot, of)
                                    });
                                    match crate::chat::send_attachment_in_layout(
                                        &s,
                                        &to_id,
                                        is_group,
                                        &path,
                                        item_caption,
                                        original_hd,
                                        layout.as_ref(),
                                    )
                                    .await
                                    {
                                        Ok((_resp, cm)) => {
                                            let _ = gui_tx_clone.send(GuiEvent::AttachmentSent {
                                                thread_id: to_id.clone(),
                                                msg: cm,
                                            });
                                        }
                                        Err(e) => {
                                            let err_s = e.to_string();
                                            crate::logger::log_error("gui::send_attachment", &err_s);
                                            let _ = gui_tx_clone.send(GuiEvent::SendFailed {
                                                thread_id: to_id.clone(),
                                                text: item_caption.to_string(),
                                                error: format!("Lỗi gửi '{fname}': {err_s}"),
                                            });
                                        }
                                    }
                                    ctx_clone.request_repaint();
                                }
                                if caption_idx.is_none() && !caption.trim().is_empty() {
                                    let s = session_clone.lock().await.clone();
                                    let client_id = crate::chat::next_client_message_id();
                                    let res = if is_group {
                                        crate::chat::send_group_message_with_client_id(
                                            &s, &to_id, &caption, client_id,
                                        )
                                        .await
                                    } else {
                                        crate::chat::send_message_with_client_id(
                                            &s, &to_id, &caption, client_id,
                                        )
                                        .await
                                    };
                                    match res {
                                        Ok(resp) => {
                                            let _ = gui_tx_clone.send(GuiEvent::MessageSent {
                                                client_message_id: client_id.to_string(),
                                                thread_id: to_id,
                                                text: caption,
                                                msg_id: extract_msg_id(&resp),
                                            });
                                        }
                                        Err(e) => {
                                            let err_s = e.to_string();
                                            crate::logger::log_error("gui::send_caption", &err_s);
                                            let _ = gui_tx_clone.send(GuiEvent::SendFailed {
                                                thread_id: to_id,
                                                text: caption,
                                                error: err_s,
                                            });
                                        }
                                    }
                                    ctx_clone.request_repaint();
                                }
                            });
                        }
                        WorkerCmd::SendMessage {
                            to_id,
                            text,
                            is_group,
                        } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let client_id = crate::chat::next_client_message_id();
                                if let Some(found_url) = crate::chat::extract_first_url(&text) {
                                    let meta = crate::chat::parse_link_metadata(&s, &found_url)
                                        .await
                                        .unwrap_or_else(|_| crate::chat::LinkMetadata {
                                            url: found_url.clone(),
                                            title: found_url.clone(),
                                            desc: String::new(),
                                            thumb: String::new(),
                                            src: "Liên kết".into(),
                                        });
                                    let _ =
                                        gui_tx_clone.send(GuiEvent::LinkPreviewReady(meta.clone()));
                                    match crate::chat::send_link_message_with_client_id(
                                        &s, &to_id, &text, &meta, is_group, client_id)
                                    .await
                                    {
                                        Ok(resp) => {
                                            let msg_id = extract_msg_id(&resp);
                                            let now = crate::clock::now_clock();
                                            let final_id = if msg_id.is_empty() {
                                                format!("out_{client_id}")
                                            } else {
                                                msg_id
                                            };
                                            let msg = ChatMessage {
                                                id: final_id,
                                                client_message_id: client_id.to_string(),
                                                sender: "Tôi".into(),
                                                text,
                                                time: now,
                                                is_outgoing: true,
                                                ts: (crate::login::unix_now() * 1000) as i64,
                                                delivery: crate::message_model::DeliveryState::ServerAccepted,
                                                link_url: Some(meta.url),
                                                link_title: if meta.title.is_empty() {
                                                    None
                                                } else {
                                                    Some(meta.title)
                                                },
                                                link_desc: if meta.desc.is_empty() {
                                                    None
                                                } else {
                                                    Some(meta.desc)
                                                },
                                                link_thumb: if meta.thumb.is_empty() {
                                                    None
                                                } else {
                                                    Some(meta.thumb)
                                                },
                                                link_src: if meta.src.is_empty() {
                                                    None
                                                } else {
                                                    Some(meta.src)
                                                },
                                                ..Default::default()
                                            };
                                            let _ = gui_tx_clone.send(GuiEvent::AttachmentSent {
                                                thread_id: to_id,
                                                msg,
                                            });
                                            ctx_clone.request_repaint();
                                            return;
                                        }
                                        Err(e) => {
                                            let err_s = e.to_string();
                                            crate::logger::log_error("gui::send_link", &err_s);
                                            let _ = gui_tx_clone.send(GuiEvent::SendFailed {
                                                thread_id: to_id,
                                                text,
                                                error: err_s,
                                            });
                                            ctx_clone.request_repaint();
                                            return;
                                        }
                                    }
                                }

                                let res = if is_group {
                                    crate::chat::send_group_message_with_client_id(&s, &to_id, &text, client_id).await
                                } else {
                                    crate::chat::send_message_with_client_id(&s, &to_id, &text, client_id).await
                                };
                                match res {
                                    Ok(resp) => {
                                        let msg_id = extract_msg_id(&resp);
                                        let _ = gui_tx_clone.send(GuiEvent::MessageSent {
                                            client_message_id: client_id.to_string(),
                                            thread_id: to_id,
                                            text,
                                            msg_id,
                                        });
                                        ctx_clone.request_repaint();
                                    }
                                    Err(e) => {
                                        let err_s = e.to_string();
                                        crate::logger::log_error("gui::send_message", &err_s);
                                        let _ = gui_tx_clone.send(GuiEvent::SendFailed {
                                            thread_id: to_id,
                                            text,
                                            error: err_s.clone(),
                                        });
                                        if crate::session::SessionStatus::from_error(&e)
                                            == crate::session::SessionStatus::Expired
                                        {
                                            if !QR_LOGIN_ACTIVE.load(std::sync::atomic::Ordering::SeqCst)
                                                && session_matches_active(&s)
                                            {
                                                let had_login = {
                                                    let mut sl = session_clone.lock().await;
                                                    if sl.login.is_none() {
                                                        false
                                                    } else {
                                                        sl.mark_expired();
                                                        let _ = sl.save_to_file("session.json");
                                                        sl.logout();
                                                        true
                                                    }
                                                };
                                                if had_login
                                                    && !QR_LOGIN_ACTIVE.swap(true, std::sync::atomic::Ordering::SeqCst)
                                                {
                                                    let _ = gui_tx_clone.send(GuiEvent::SessionExpired(
                                                        "Không thể gửi vì phiên zpw_sek đã hết hạn".into(),
                                                    ));
                                                    if let Some(tx) = WORKER_TX.get() {
                                                        let _ = tx.send(WorkerCmd::RequestQr);
                                                    }
                                                }
                                            }
                                        }
                                        ctx_clone.request_repaint();
                                    }
                                }
                            });
                        }
                        WorkerCmd::SendQuote {
                            to_id,
                            text,
                            quoted,
                            is_group,
                        } => {
                            let session_clone = session.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                let client_id = crate::chat::next_client_message_id();
                                match crate::chat::send_quote_message_with_client_id(
                                    &s, &to_id, &text, &quoted, is_group, client_id)
                                .await
                                {
                                    Ok(resp) => {
                                        let _ = gui_tx_clone.send(GuiEvent::QuoteSent {
                                            client_message_id: client_id.to_string(),
                                            thread_id: to_id,
                                            text,
                                            msg_id: extract_msg_id(&resp),
                                            quoted,
                                        });
                                    }
                                    Err(e) => {
                                        let err_s = e.to_string();
                                        crate::logger::log_error("gui::send_quote", &err_s);
                                        let _ = gui_tx_clone.send(GuiEvent::SendFailed {
                                            thread_id: to_id,
                                            text,
                                            error: err_s,
                                        });
                                    }
                                }
                                ctx_clone.request_repaint();
                            });
                        }
                        WorkerCmd::PollMessages {
                            account_uin,
                            epoch: poll_epoch,
                            known_threads,
                        } => {
                            static IS_POLLING: std::sync::atomic::AtomicBool =
                                std::sync::atomic::AtomicBool::new(false);
                            if IS_POLLING.swap(true, std::sync::atomic::Ordering::SeqCst) {
                                continue;
                            }

                            let session_clone = session.clone();
                            let poll_clone = poll_state.clone();
                            let gui_tx_clone = gui_tx.clone();
                            let ctx_clone = wake_ctx.clone();
                            tokio::spawn(async move {
                                let s = session_clone.lock().await.clone();
                                if s.login.is_some()
                                    && session_matches_activation(&s, &account_uin, poll_epoch)
                                {
                                    let mut temp_threads: Vec<Thread> = known_threads
                                        .into_iter()
                                        .map(|(id, name, is_group)| Thread {
                                            presentation: Default::default(),
                                            unread: Default::default(),
                                            id,
                                            name,
                                            preview: String::new(),
                                            time: String::new(),
                                            avatar: None,
                                            is_group,
                                            messages: Vec::new(),
                                            vanish: None,
                                        })
                                        .collect();

                                    let mut poll_err: Option<anyhow::Error> = None;
                                    for _ in 0..3 {
                                        if !session_matches_activation(&s, &account_uin, poll_epoch)
                                        {
                                            break;
                                        }
                                        let poll_res = {
                                            let mut ps = poll_clone.lock().await;
                                            crate::chat::get_chat_from_polling(&s, &mut ps).await
                                        };
                                        match poll_res {
                                            Ok(lp_resp) => {
                                                crate::chat::merge_previews_for_account(
                                                    &mut temp_threads,
                                                    &lp_resp,
                                                    Some(&account_uin),
                                                );
                                                let data_node =
                                                    lp_resp.get("data").unwrap_or(&lp_resp);
                                                let sync_evs =
                                                    crate::chat::extract_sync_control_events_v2(
                                                        data_node,
                                                    );
                                                if !sync_evs.is_empty() {
                                                    let s_sync = s.clone();
                                                    let gui_tx_sync = gui_tx_clone.clone();
                                                    let ctx_sync = ctx_clone.clone();
                                                    tokio::spawn(async move {
                                                        handle_mobile_sync_controls(
                                                            sync_evs,
                                                            s_sync,
                                                            gui_tx_sync,
                                                            ctx_sync,
                                                            false,
                                                        )
                                                        .await;
                                                    });
                                                }
                                                let more = data_node
                                                    .get("more")
                                                    .and_then(serde_json::Value::as_i64)
                                                    .unwrap_or(0);
                                                let has_reset = data_node
                                                    .get("resetLastActionId")
                                                    .and_then(serde_json::Value::as_str)
                                                    .map(|r| r != "0" && !r.is_empty())
                                                    .unwrap_or(false);
                                                if more == 0 && !has_reset {
                                                    break;
                                                }
                                            }
                                            Err(e) => {
                                                poll_err = Some(e);
                                                break;
                                            }
                                        }
                                    }

                                    match poll_err {
                                        Some(e) => {
                                            if !session_matches_active(&s)
                                                || crate::account_manager::account_epoch() != poll_epoch
                                            {
                                                IS_POLLING.store(false, std::sync::atomic::Ordering::SeqCst);
                                                return;
                                            }
                                            if crate::session::SessionStatus::from_error(&e)
                                                == crate::session::SessionStatus::Expired
                                            {
                                                if QR_LOGIN_ACTIVE.load(std::sync::atomic::Ordering::SeqCst)
                                                    || !session_matches_active(&s)
                                                {
                                                    IS_POLLING.store(false, std::sync::atomic::Ordering::SeqCst);
                                                    return;
                                                }
                                                let should_request_qr = {
                                                    let mut sl = session_clone.lock().await;
                                                    if sl.login.is_none() {
                                                        false
                                                    } else {
                                                        sl.mark_expired();
                                                        let _ = sl.save_to_file("session.json");
                                                        sl.logout();
                                                        true
                                                    }
                                                };
                                                if should_request_qr
                                                    && !QR_LOGIN_ACTIVE.swap(true, std::sync::atomic::Ordering::SeqCst)
                                                {
                                                    let _ = gui_tx_clone.send(GuiEvent::SessionExpired(
                                                        "Phiên đăng nhập (zpw_sek) đã hết hạn".into(),
                                                    ));
                                                    ctx_clone.request_repaint();
                                                    if let Some(tx) = WORKER_TX.get() {
                                                        let _ = tx.send(WorkerCmd::RequestQr);
                                                    }
                                                }
                                            } else {
                                                // The session is untouched: report and retry on
                                                // the next poll instead of logging the user out.
                                                crate::logger::log_error(
                                                    "gui::poll_messages",
                                                    &e.to_string(),
                                                );
                                                let _ = gui_tx_clone.send(
                                                    GuiEvent::SessionUnreachable(e.to_string()),
                                                );
                                                ctx_clone.request_repaint();
                                            }
                                        }
                                        None => {
                                            if !session_matches_activation(
                                                &s, &account_uin, poll_epoch,
                                            ) {
                                                IS_POLLING.store(false, std::sync::atomic::Ordering::SeqCst);
                                                return;
                                            }
                                            temp_threads.retain(|t| !t.messages.is_empty());
                                            if !temp_threads.is_empty() {
                                                let fingerprint = |ts: &[Thread]| -> u64 {
                                                    use std::hash::{Hash, Hasher};
                                                    let mut h = std::collections::hash_map::DefaultHasher::new();
                                                    for th in ts {
                                                        th.id.hash(&mut h);
                                                        th.preview.hash(&mut h);
                                                        th.messages.len().hash(&mut h);
                                                        th.messages
                                                            .last()
                                                            .map(|m| m.id.clone())
                                                            .unwrap_or_default()
                                                            .hash(&mut h);
                                                        th.unread.last_seen_id.hash(&mut h);
                                                        th.unread.unread_ids.len().hash(&mut h);
                                                        th.unread.marked_unread.hash(&mut h);
                                                        for m in &th.messages {
                                                            if let Some(ref loc) = m.location {
                                                                m.id.hash(&mut h);
                                                                loc.lat.to_bits().hash(&mut h);
                                                                loc.lon.to_bits().hash(&mut h);
                                                                loc.label.hash(&mut h);
                                                                loc.address.hash(&mut h);
                                                                loc.map_url.hash(&mut h);
                                                                loc.is_live.hash(&mut h);
                                                            }
                                                        }
                                                    }
                                                    h.finish()
                                                };
                                                static LAST_SENT: std::sync::Mutex<(u64, u64)> =
                                                    std::sync::Mutex::new((0, 0));
                                                let fp = fingerprint(&temp_threads);
                                                let is_fresh = match LAST_SENT.lock() {
                                                    Ok(mut g) => {
                                                        if *g == (poll_epoch, fp) {
                                                            false
                                                        } else {
                                                            *g = (poll_epoch, fp);
                                                            true
                                                        }
                                                    }
                                                    Err(_) => true,
                                                };
                                                if is_fresh
                                                    && session_matches_activation(
                                                        &s, &account_uin, poll_epoch,
                                                    )
                                                {
                                                    let _ = gui_tx_clone.send(
                                                        GuiEvent::LiveThreadsUpdated {
                                                            account: account_uin.clone(),
                                                            epoch: poll_epoch,
                                                            threads: temp_threads.clone(),
                                                        },
                                                    );
                                                    ctx_clone.request_repaint();
                                                }
                                                let needs_resolve = temp_threads.iter().any(|t| {
                                                    !t.presentation.contact_name
                                                        && (t.name.is_empty()
                                                            || crate::chat::is_placeholder_thread_name(&t.name, &t.id)
                                                            || crate::chat::is_generic_thread_name(&t.name))
                                                });
                                                if needs_resolve {
                                                    crate::chat::resolve_thread_names(
                                                        &s,
                                                        &mut temp_threads,
                                                    )
                                                    .await;
                                                    if session_matches_activation(
                                                        &s, &account_uin, poll_epoch,
                                                    ) {
                                                        let _ = gui_tx_clone.send(
                                                            GuiEvent::ThreadsUpdated {
                                                                account: account_uin.clone(),
                                                                epoch: poll_epoch,
                                                                threads: temp_threads.clone(),
                                                            },
                                                        );
                                                        ctx_clone.request_repaint();
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                IS_POLLING.store(false, std::sync::atomic::Ordering::SeqCst);
                            });
                        }
                    }
                }
            });
        })
    {
        let _ = gui_tx_spawn_err.send(GuiEvent::StatusUpdate(format!(
            "Không thể khởi tạo luồng nền zalo-worker: {err}"
        )));
    }
}






/// Maximum pixel dimension for decoded GUI textures by key prefix.
pub(crate) fn target_decode_max_dim(key: &str) -> u32 {
    if key.starts_with("avt_") || key.starts_with("ava_") {
        128
    } else if key.starts_with("hd_") {
        2048
    } else {
        720
    }
}

/// Extract the first video frame via the system `ffmpeg` into a downscaled RGBA thumbnail.
/// Called on a blocking thread; returns `None` on any failure (no ffmpeg, bad bytes,
/// decode error) so the caller can keep the fallback card.
/// Decode an image in memory using `image::load_from_memory` (PNG/JPEG/GIF/WebP/BMP/ICO/TIFF/QOI/PNM),
/// then extension-hinted `load_from_memory_with_format` (e.g. TGA), falling back to `ffmpeg` pipe
/// transcoding (e.g. AVIF/HEIC/JXL) when available.
fn decode_image_with_fallback(
    bytes: &[u8],
    hint_url_or_path: &str,
) -> Option<(image::DynamicImage, Option<Vec<u8>>)> {
    if let Ok(img) = image::load_from_memory(bytes) {
        return Some((img, None));
    }
    let clean_hint = hint_url_or_path
        .split(['?', '#'])
        .next()
        .unwrap_or(hint_url_or_path);
    if let Some(ext) = std::path::Path::new(clean_hint)
        .extension()
        .and_then(|e| e.to_str())
    {
        if let Some(fmt) = image::ImageFormat::from_extension(ext) {
            if let Ok(img) = image::load_from_memory_with_format(bytes, fmt) {
                return Some((img, None));
            }
        }
    }
    if !crate::ffmpeg::is_ffmpeg_available() {
        return None;
    }
    let png_bytes = transcode_pipe_to_png_with_ffmpeg(bytes, None)?;
    let img = image::load_from_memory(&png_bytes).ok()?;
    Some((img, Some(png_bytes)))
}

const FFMPEG_TRANSCODE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);
const MAX_TRANSCODE_PNG_BYTES: usize = 32 * 1024 * 1024;





pub(super) static WORKER_TX: std::sync::OnceLock<tokio::sync::mpsc::UnboundedSender<WorkerCmd>> =
    std::sync::OnceLock::new();

static QR_LOGIN_ACTIVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Increment and return the current poll-cursor reset generation.
fn bump_poll_reset_epoch() -> u64 {
    POLL_RESET_EPOCH
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        .wrapping_add(1)
}

/// Transcode stdin media bytes to PNG via `ffmpeg` without flashing a console window on Windows.
fn transcode_pipe_to_png_with_ffmpeg(bytes: &[u8], vf: Option<&str>) -> Option<Vec<u8>> {
    let mut cmd = crate::ffmpeg::ffmpeg_command();
    cmd.args(["-hide_banner", "-loglevel", "error", "-i", "pipe:0", "-vframes", "1"]);
    if let Some(filter) = vf {
        cmd.args(["-vf", filter]);
    }
    cmd.args(["-f", "image2pipe", "-vcodec", "png", "pipe:1"]);
    crate::ffmpeg::run_bounded_pipe_command(
        &mut cmd,
        Some(bytes),
        FFMPEG_TRANSCODE_TIMEOUT,
        MAX_TRANSCODE_PNG_BYTES,
    )
}

/// Monotonic generation counter bumped whenever poll cursors are reset or a new login starts.
static POLL_RESET_EPOCH: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

