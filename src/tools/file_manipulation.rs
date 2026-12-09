use rig::prelude::*;
use rig::tool::ToolContext;
use serde::Deserialize;
use serde_json::json;

use crate::application::services::file_service::FileService;
use crate::domain::error::DomainError;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Actions {
    Save,
    Load,
    ReadPortion,
}

#[derive(Deserialize)]
pub struct AddArgs<'a> {
    path: &'a str,
    data: Option<&'a [u8]>,
    start: Option<u64>,
    end: Option<u64>,
    action: Actions,
}
