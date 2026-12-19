# AGENTS.md

Native Rust Zalo client (`ctdozlite`). Commands: `python -B scripts/check_invariants.py` | `cargo build --locked` | `cargo build --release --locked --bin olaz` | `cargo test --locked` | `cargo clippy --all-targets -- -D warnings`. Requires `CMAKE_POLICY_VERSION_MINIMUM=3.5` on CMake 4.x.

## Irreducible Guardrails

- **Language contract:** Rust comments and log lines are English; user-facing UI/warning/error strings are Vietnamese — **except `src/gui/gpui_ui/`, which is English by explicit user request**.
- **Verification placement:** Put regression suites under `tests/` (not `#[cfg(test)]` inside `src/`), use `:memory:` SQLite, and make zero live network or real `session.json` calls.
- **Protocol & crypto safety:** Do not alter cipher/signing flows without `docs/re-notes/` capture evidence; compare secrets in constant time, zeroize key buffers, and never log/commit `session.json`, `*.db`, cookies, `zpw_sek`, `zpw_enk`, or IMEI.
- **Git gate:** Never run `git commit` or `git push` without explicit approval.

## Default GPUI GUI

- Read `src/gui/gpui_ui/AGENTS.md` before changing the default GUI (`--gui`); it documents the design source, module map, key model, buffer/child-index invariants, and known gaps.
- Never drive the live app with automated keystrokes or send test messages. Use `cargo test --locked --test gpui_ui_logic` for logic checks; `ctdozlite --gui-egui` remains the legacy feature-complete GUI.

## Automated Rule Enforcement

| Rule | Enforced by |
| :--- | :--- |
| Panic-free `.unwrap()`/`.expect()` & `.clamp()` (`R1`, `R2`); boundaries, timers & popup (`R3`–`R8`) | `scripts/check_invariants.py` |
| `endpoints.rs` hosts (`R9`), `allow` ratchet (`R10`), no `re-notes/` (`R11`), `group_wire_id` (`R12`) | `scripts/check_invariants.py` |
