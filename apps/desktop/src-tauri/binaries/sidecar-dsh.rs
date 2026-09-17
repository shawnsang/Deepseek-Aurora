//! Entry point for the Windows dsh sidecar.
//!
//! Windows can't `CreateProcessW` a `.cmd`/`.sh` launcher directly, so the
//! Tauri sidecar contract needs a real `.exe`. This thin native shim resolves
//! the bundled portable Node runtime + the staged `dsh-entry.mjs` under
//! `resources/` and forwards `argv` plus the stdio pipes so the readiness
//! protocol (`dsh web: http://127.0.0.1:<port>`) flows back through stdout.

use std::env;
use std::process::{Command, Stdio};

fn main() {
    // The staged tree sits under `<install>/resources/{node,dsh}`. The
    // externalBin sidecar itself is copied next to the app `.exe`, so
    // `resources/` is a sibling of this binary at runtime.
    let exe_dir = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_default();

    let res = exe_dir.join("resources");
    let node = res.join("node").join("node.exe");
    let entry = res.join("dsh").join("dsh-entry.mjs");

    // Forward all args (Tauri passes `web --port 0 --no-open`) verbatim.
    let args: Vec<_> = env::args_os().skip(1).collect();

    let status = Command::new(&node)
        .arg(&entry)
        .args(&args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status();

    match status {
        Ok(s) => std::process::exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("[dsh-sidecar] failed to spawn node: {e}");
            eprintln!("[dsh-sidecar]   node:  {}", node.display());
            eprintln!("[dsh-sidecar]   entry: {}", entry.display());
            std::process::exit(1);
        }
    }
}
