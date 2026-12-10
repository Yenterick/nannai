use rig::prelude::*;
use rig::tool::ToolContext;
use serde::Deserialize;
use serde_json::json;

use crate::application::services::pdf_service::PdfService;
use crate::domain::error::DomainError;

#[derive(Deserialize)]
pub struct AddArgs {
    path: String,
}

pub struct PdfReader {
    pdf_service: PdfService,
}

impl PdfReader {
    pub fn new(pdf_service: PdfService) -> Self {
        Self { pdf_service }
    }
}

impl Tool for PdfReader {
    const NAME: &'static str = "pdf_reader";
    type Args = AddArgs;
    type Output = String;
    type Error = DomainError;

    fn description(&self) -> String {
        "Read a local PDF file from disk and extract its full text content formatted as Markdown. \
        Use this whenever you need to inspect, summarize, or extract text and headings from a PDF document. \
        Pass the file path in `path`. Returns the extracted Markdown string of all pages."
            .to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "File path to the PDF document to read"
                }
            },
            "required": ["path"]
        })
    }

    async fn call(
        &self,
        _ctx: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        self.pdf_service.read_pdf(&args.path.to_string())
    }
}
