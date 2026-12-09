use rig::prelude::*;
use rig::tool::ToolContext;
use serde::Deserialize;
use serde_json::json;

use crate::application::services::binary_service::{BinaryService, ProcessOutcome};
use crate::domain::error::DomainError;

#[derive(Deserialize)]
pub struct AddArgs {
    cmd: String,
    args: Vec<String>,
    dir: Option<String>,
    environment_variables: Option<Vec<(String, String)>>,
}

pub struct ExecuteProcess {
    binary_service: BinaryService,
}

impl ExecuteProcess {
    pub fn new(binary_service: BinaryService) -> Self {
        Self { binary_service }
    }
}

impl Tool for ExecuteProcess {
    const NAME: &'static str = "execute_process";
    type Args = AddArgs;
    type Output = ProcessOutcome;
    type Error = DomainError;

    fn description(&self) -> String {
        "Execute a local CLI binary, system command, or desktop GUI application on the host OS. \
    Use this for launching applications (e.g., Spotify, browser, terminal), running build/dev tools \
    (e.g., cargo, git, docker), or checking system state. Do NOT use this for standard file reading, \
    writing, moving, or deleting—use `file_manipulation` for those instead. \
    Pass the executable name in `cmd` and separate flags/arguments in `args`. \
    Short-lived commands return their exit code, stdout, and stderr; long-running GUI apps return \
    status `running_in_background`, which means they launched successfully."
        .to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!(
            {
                "type": "object",
                "properties": {
                    "cmd": { "type": "string", "description": "Command to execute on the child process" },
                    "args": { "type": "array", "items": { "type": "string" }, "description": "Args to add to the command" },
                    "dir": { "type": "string", "description": "Directory in which you wanna execute the commnad" },
                    "environment_variables": {
                        "type": "array",
                        "items": { "type": "array", "items": { "type": "string" }, "minItems": 2, "maxItems": 2 },
                        "description": "Environment variables as [key, value] pairs"
                    }
                },
                "required": ["cmd", "args"]
            }
        )
    }

    async fn call(
        &self,
        _ctx: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        let cmd_args = args
            .args
            .into_iter()
            .filter(|arg| !arg.trim().is_empty())
            .collect();

        self.binary_service
            .execute_binary(args.cmd, cmd_args, args.dir, args.environment_variables)
            .await
    }
}
