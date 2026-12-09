use futures::io;
use rig::prelude::*;
use rig::tool::ToolContext;
use serde::Deserialize;
use serde_json::json;

use crate::application::services::file_service::FileService;
use crate::domain::error::DomainError;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Save,
    Load,
    ReadPortion,
}

#[derive(Deserialize)]
pub struct AddArgs {
    path: String,
    data: Option<Vec<u8>>,
    start: Option<u64>,
    end: Option<u64>,
    action: Action,
}

pub struct FileManipulation {
    file_service: FileService,
}

impl FileManipulation {
    pub fn new(file_service: FileService) -> Self {
        Self { file_service }
    }
}

impl Tool for FileManipulation {
    const NAME: &'static str = "file_manipulation";
    type Args = AddArgs;
    type Output = String;
    type Error = DomainError;

    fn description(&self) -> String {
        "Perform structured local file I/O directly without spawning a shell. \
    Use this tool instead of `execute_process` whenever you need to save, read, or inspect a byte range \
    of a local file. Pass `path` and `action` (`save`, `load`, or `read_portion`): `save` writes `data` \
    to `path`; `load` reads the full file at `path`; `read_portion` reads a slice of `path` using \
    `start` and `end` byte offsets (helpful for large files). Returns the loaded content or a \
    confirmation status."
        .to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["save", "load", "read_portion"],
                    "description": "The file operation to perform: 'save' writes data to path, 'load' reads the entire file, and 'read_portion' reads a byte slice using start and end."
                },
                "path": {
                    "type": "string",
                    "description": "Target local file path."
                },
                "data": {
                    "type": "array",
                    "items": { "type": "integer", "minimum": 0, "maximum": 255 },
                    "description": "Raw bytes to write to the file (required when action is 'save')."
                },
                "start": {
                    "type": "integer",
                    "minimum": 0,
                    "description": "Starting byte offset (inclusive) when action is 'read_portion'."
                },
                "end": {
                    "type": "integer",
                    "minimum": 0,
                    "description": "Ending byte offset (exclusive) when action is 'read_portion'."
                }
            },
            "required": ["action", "path"]
        })
    }

    async fn call(
        &self,
        _ctx: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        match args.action {
            Action::Save => {
                let bytes = args.data.as_deref().ok_or_else(|| {
                    DomainError::Internal("`data` is required when action is `save`".into())
                })?;

                self.file_service
                    .save_bytes_to_file(bytes, &args.path)
                    .await
                    .map_err(|e| DomainError::Internal(e.to_string()))?;

                Ok(format!("File saved successfully at {}", args.path))
            }
            Action::Load => {
                let bytes = self
                    .file_service
                    .load_bytes_from_file(&args.path)
                    .await
                    .map_err(|e| DomainError::Internal(e.to_string()))?;

                Ok(String::from_utf8_lossy(&bytes).into_owned())
            }
            Action::ReadPortion => {
                let start = args.start.ok_or_else(|| {
                    DomainError::Internal(
                        "`start` is required when action is `read_portion`".into(),
                    )
                })?;
                let end = args.end.ok_or_else(|| {
                    DomainError::Internal("`end` is required when action is `read_portion`".into())
                })?;

                let bytes = self
                    .file_service
                    .read_portion_of_file(&args.path, start, end)
                    .await
                    .map_err(|e| DomainError::Internal(e.to_string()))?;

                Ok(String::from_utf8_lossy(&bytes).into_owned())
            }
        }
    }
}
