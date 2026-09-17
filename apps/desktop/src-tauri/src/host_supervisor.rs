//! Sidecar supervisor — spawns the (mock) harness, watches its stdout for the
//! canonical readiness line, and emits it back through a channel.
//!
//! This module is the Rust counterpart of
//! `deepseek-harness-studio/apps/desktop/src/host-supervisor.ts`. The real
//! `@deepseek-ai/dsh` CLI sidecar (M2) will plug into the same `on_ready`
//! callback unchanged.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use tauri::AppHandle;
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;

const SIDECAR_NAME: &str = "dsh";
const READY_TIMEOUT: Duration = Duration::from_secs(60);

/// Spawn the harness sidecar and return the URL it advertises via stdout,
/// or `Err` if no readiness line appears within `READY_TIMEOUT`.
pub fn spawn_and_wait_for_ready(
    app: &AppHandle,
) -> Result<(String, tauri_plugin_shell::process::CommandChild), String> {
    let cmd = app
    .shell()
    .sidecar(SIDECAR_NAME)
    .map_err(|e| e.to_string())?
    // `--no-open` keeps the bundled dsh web server from launching the system
    // browser — Aurora's own webview navigates to the readiness URL itself.
    .args(["web", "--port", "0", "--no-open"]);
    let (mut rx, child) = cmd.spawn().map_err(|e| {
        format!("failed to spawn {SIDECAR_NAME} sidecar: {e}")
    })?;

    let (tx, rx_url) = mpsc::channel::<String>();

    thread::spawn(move || {
        while let Some(event) = rx.blocking_recv() {
            match event {
                CommandEvent::Stdout(bytes) => {
                    if let Ok(text) = std::str::from_utf8(&bytes) {
                        for line in text.lines() {
                            match crate::readiness::parse_readiness_line(line) {
                                Ok(Some(url)) => {
                                    let _ = tx.send(url);
                                    return;
                                }
                                Ok(None) => {
                                    // Not a readiness line — keep scanning.
                                    log::debug!("[sidecar] {line}");
                                }
                                Err(err) => {
                                    log::error!("[readiness] {err}");
                                }
                            }
                        }
                    }
                }
                CommandEvent::Stderr(bytes) => {
                    if let Ok(text) = std::str::from_utf8(&bytes) {
                        for line in text.lines() {
                            log::warn!("[sidecar stderr] {line}");
                        }
                    }
                }
                CommandEvent::Error(err) => {
                    log::error!("[sidecar error] {err}");
                }
                CommandEvent::Terminated(code) => {
                    log::info!("[sidecar terminated] code={code:?}");
                    return;
                }
                _ => {}
            }
        }
    });

    match rx_url.recv_timeout(READY_TIMEOUT) {
        Ok(url) => Ok((url, child)),
        Err(_) => Err(format!(
            "sidecar did not emit readiness line within {} s",
            READY_TIMEOUT.as_secs()
        )),
    }
}