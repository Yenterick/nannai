use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{Value, json};
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

use crate::domain::ports::tool::Tool;

const DEFAULT_TIMEOUT_SECS: u64 = 60;
const MAX_OUTPUT_CHARS: usize = 8000;

/// Executes a program with its flags/arguments (no shell involved).
pub struct RunCommandTool;

#[derive(Deserialize)]
struct Args {
    program: String,
    #[serde(default)]
    args: Vec<String>,
    cwd: Option<String>,
    /// Launch and forget (GUI apps, daemons) instead of waiting for exit.
    #[serde(default)]
    detach: bool,
    timeout_secs: Option<u64>,
}

fn truncate(s: &str) -> String {
    if s.chars().count() <= MAX_OUTPUT_CHARS {
        return s.to_string();
    }
    let head: String = s.chars().take(MAX_OUTPUT_CHARS).collect();
    format!("{head}\n...[truncated]")
}

#[async_trait]
impl Tool for RunCommandTool {
    fn name(&self) -> &str {
        "run_command"
    }

    fn description(&self) -> &str {
        "Run a program on the user's machine with optional flags/arguments (no shell, so no pipes or \
         redirects; use program \"sh\" with args [\"-c\", \"...\"] if a shell is needed). Set detach=true \
         for GUI apps or long-running processes (e.g. spotify) so it returns immediately. Returns \
         exit code, stdout and stderr."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "program": { "type": "string", "description": "Executable name or path, e.g. \"ls\" or \"spotify\"" },
                "args": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Arguments and flags, one per element, e.g. [\"-la\", \"/tmp\"]"
                },
                "cwd": { "type": "string", "description": "Working directory (optional)" },
                "detach": { "type": "boolean", "description": "Launch without waiting for it to exit (default false)" },
                "timeout_secs": { "type": "integer", "description": "Max seconds to wait when not detached (default 60)" }
            },
            "required": ["program"]
        })
    }

    async fn call(&self, args: Value) -> Result<String, String> {
        let args: Args = serde_json::from_value(args).map_err(|e| format!("invalid arguments: {e}"))?;

        let mut cmd = Command::new(&args.program);
        cmd.args(&args.args).stdin(Stdio::null());
        if let Some(cwd) = &args.cwd {
            cmd.current_dir(cwd);
        }

        if args.detach {
            cmd.stdout(Stdio::null()).stderr(Stdio::null());
            #[cfg(unix)]
            cmd.process_group(0);
            let child = cmd
                .spawn()
                .map_err(|e| format!("failed to launch `{}`: {e}", args.program))?;
            return Ok(format!(
                "launched `{}` detached (pid {})",
                args.program,
                child.id().map(|p| p.to_string()).unwrap_or_else(|| "?".into())
            ));
        }

        cmd.kill_on_drop(true);
        let timeout = Duration::from_secs(args.timeout_secs.unwrap_or(DEFAULT_TIMEOUT_SECS));
        let output = tokio::time::timeout(timeout, cmd.output())
            .await
            .map_err(|_| format!("`{}` timed out after {}s", args.program, timeout.as_secs()))?
            .map_err(|e| format!("failed to run `{}`: {e}", args.program))?;

        Ok(format!(
            "exit code: {}\nstdout:\n{}\nstderr:\n{}",
            output.status.code().map(|c| c.to_string()).unwrap_or_else(|| "signal".into()),
            truncate(&String::from_utf8_lossy(&output.stdout)),
            truncate(&String::from_utf8_lossy(&output.stderr)),
        ))
    }
}
