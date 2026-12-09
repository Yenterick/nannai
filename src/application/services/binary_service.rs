use std::{process::Stdio, time::Duration};

use serde::Serialize;
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::Command,
    sync::oneshot,
    time::timeout,
};

use crate::domain::error::DomainError;

const DETACH_AFTER: Duration = Duration::from_secs(5);
const MAX_OUTPUT_BYTES: usize = 16 * 1024;

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ProcessOutcome {
    Exited {
        exit_code: Option<i32>,
        stdout: String,
        stderr: String,
    },
    RunningInBackground {
        pid: Option<u32>,
        message: String,
    },
}

pub struct BinaryService;

impl BinaryService {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute_binary(
        &self,
        cmd: String,
        args: Vec<String>,
        dir: Option<String>,
        environment_variables: Option<Vec<(String, String)>>,
    ) -> Result<ProcessOutcome, DomainError> {
        let mut command = Command::new(&cmd);
        command.args(&args);

        if let Some(dir) = dir {
            command.current_dir(dir);
        }

        if let Some(env) = environment_variables {
            command.envs(env);
        }

        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(false);

        let mut child = command
            .spawn()
            .map_err(|e| DomainError::Internal(format!("Failed to spawn {cmd}: {e}")))?;

        let pid = child.id();
        let stdout = drain(child.stdout.take());
        let stderr = drain(child.stderr.take());

        let (done_tx, done_rx) = oneshot::channel();
        tokio::spawn(async move {
            let status = child.wait().await;
            let _ = done_tx.send(status);
        });

        match timeout(DETACH_AFTER, done_rx).await {
            Ok(Ok(Ok(status))) => Ok(ProcessOutcome::Exited {
                exit_code: status.code(),
                stdout: stdout.await.unwrap_or_default(),
                stderr: stderr.await.unwrap_or_default(),
            }),
            Ok(Ok(Err(e))) => Err(DomainError::Internal(format!(
                "Failed waiting on {cmd}: {e}"
            ))),
            Ok(Err(_)) => Err(DomainError::Internal(format!(
                "Lost track of {cmd} while waiting"
            ))),
            Err(_) => Ok(ProcessOutcome::RunningInBackground {
                pid,
                message: format!(
                    "'{cmd}' started successfully and is still running in the background"
                ),
            }),
        }
    }
}

fn drain<R>(pipe: Option<R>) -> tokio::task::JoinHandle<String>
where
    R: AsyncRead + Unpin + Send + 'static,
{
    tokio::spawn(async move {
        let Some(mut pipe) = pipe else {
            return String::new();
        };
        let mut kept = Vec::new();
        let mut buf = [0u8; 4096];
        while let Ok(n) = pipe.read(&mut buf).await {
            if n == 0 {
                break;
            }
            let room = MAX_OUTPUT_BYTES.saturating_sub(kept.len());
            kept.extend_from_slice(&buf[..n.min(room)]);
        }
        String::from_utf8_lossy(&kept).into_owned()
    })
}
