use std::path::Path;
use std::sync::Arc;

use rig::prelude::*;
use rig::tool::ToolContext;
use serde::Deserialize;
use serde_json::json;

use crate::application::services::knowledge_service::KnowledgeService;
use crate::application::services::pdf_service::PdfService;
use crate::domain::error::DomainError;
use crate::domain::models::knowledge_chunk::KnowledgeChunk;

const DEFAULT_DOCUMENT_LIMIT: i64 = 5;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    IngestPdf,
    IngestDirectory,
    Search,
}

#[derive(Deserialize)]
pub struct KnowledgeBaseArgs {
    action: Action,
    path: Option<String>,
    query: Option<String>,
    source: Option<String>,
    limit: Option<i64>,
    recursive: Option<bool>,
}

pub struct KnowledgeBase {
    pdf_service: PdfService,
    knowledge_service: Arc<KnowledgeService>,
}

impl KnowledgeBase {
    pub fn new(pdf_service: PdfService, knowledge_service: Arc<KnowledgeService>) -> Self {
        Self {
            pdf_service,
            knowledge_service,
        }
    }

    async fn ingest_pdf(&self, path: &str) -> Result<String, DomainError> {
        let source = canonical_source(path);

        if !Path::new(&source).is_file() {
            return Err(DomainError::Internal(format!(
                "File not found: {source}. Locate the PDF first with execute_process \
                (e.g. `find {} -iname \"*.pdf\"`) and pass the exact path it returns.",
                home_dir()
            )));
        }

        let text = self.pdf_service.read_pdf(&source)?;

        if text.trim().is_empty() {
            return Err(DomainError::Internal(format!(
                "No text could be extracted from {source}; it may be a scanned PDF"
            )));
        }

        let chunks = self.knowledge_service.ingest(&source, &text).await?;

        Ok(json!({
            "status": "ingested",
            "source": source,
            "chunks": chunks.len(),
        })
        .to_string())
    }

    async fn ingest_directory(&self, path: &str, recursive: bool) -> Result<String, DomainError> {
        let dir = canonical_source(path);

        if !Path::new(&dir).is_dir() {
            return Err(DomainError::Internal(format!(
                "Directory not found: {dir}. Pass an existing folder path."
            )));
        }

        let mut pdfs = Vec::new();
        collect_pdfs(Path::new(&dir), recursive, &mut pdfs);
        pdfs.sort();

        if pdfs.is_empty() {
            return Ok(json!({ "status": "no_pdfs_found", "directory": dir }).to_string());
        }

        let mut ingested = Vec::new();
        let mut failed = Vec::new();

        for pdf in &pdfs {
            let pdf = pdf.to_string_lossy();
            match self.ingest_pdf(&pdf).await {
                Ok(_) => ingested.push(pdf.into_owned()),
                Err(e) => failed.push(json!({ "source": pdf, "error": e.to_string() })),
            }
        }

        Ok(json!({
            "status": "done",
            "directory": dir,
            "found": pdfs.len(),
            "ingested": ingested,
            "failed": failed,
        })
        .to_string())
    }

    async fn search(
        &self,
        query: &str,
        source: Option<&str>,
        limit: Option<i64>,
    ) -> Result<String, DomainError> {
        let chunks = match source {
            Some(source) => {
                self.knowledge_service
                    .search_in_document(
                        &canonical_source(source),
                        query,
                        limit.unwrap_or(DEFAULT_DOCUMENT_LIMIT),
                    )
                    .await?
            }
            None => self.knowledge_service.search(query).await?,
        };

        if chunks.is_empty() {
            return Ok("No matching knowledge found. Ingest relevant PDFs first.".to_string());
        }

        Ok(format_chunks(&chunks))
    }
}

fn home_dir() -> String {
    std::env::var("HOME").unwrap_or_else(|_| "~".to_string())
}

fn expand_home(path: &str) -> String {
    match path.strip_prefix("~/") {
        Some(rest) => format!("{}/{rest}", home_dir()),
        None if path == "~" => home_dir(),
        None => path.to_string(),
    }
}

fn canonical_source(path: &str) -> String {
    let expanded = expand_home(path.trim());
    std::fs::canonicalize(Path::new(&expanded))
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or(expanded)
}

fn collect_pdfs(dir: &Path, recursive: bool, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };

        if file_type.is_dir() {
            let hidden = path
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('.'));
            if recursive && !hidden {
                collect_pdfs(&path, recursive, out);
            }
        } else if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
        {
            out.push(path);
        }
    }
}

fn format_chunks(chunks: &[KnowledgeChunk]) -> String {
    chunks
        .iter()
        .enumerate()
        .map(|(i, c)| format!("[{}] source: {}\n{}", i + 1, c.source, c.content))
        .collect::<Vec<_>>()
        .join("\n\n---\n\n")
}

fn required<'a>(value: &'a Option<String>, name: &str) -> Result<&'a str, DomainError> {
    value
        .as_deref()
        .filter(|v| !v.trim().is_empty())
        .ok_or_else(|| DomainError::Internal(format!("`{name}` is required for this action")))
}

impl Tool for KnowledgeBase {
    const NAME: &'static str = "knowledge_base";
    type Args = KnowledgeBaseArgs;
    type Output = String;
    type Error = DomainError;

    fn description(&self) -> String {
        "Long-term searchable memory of documents (RAG). \
        `ingest_pdf` reads a local PDF at `path`, splits it into chunks, embeds them and stores them \
        so they can be searched later; re-ingesting the same file replaces its previous chunks. \
        `ingest_directory` ingests every PDF inside the folder at `path` in a single call \
        (subfolders too unless `recursive` is false) — prefer it over many `ingest_pdf` calls. \
        `search` finds the stored chunks most relevant to `query`; pass `source` (a PDF path) to search \
        only inside that document, and optionally `limit`. Use `search` before answering questions \
        about documents the user has ingested, and cite the returned sources."
            .to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["ingest_pdf", "ingest_directory", "search"],
                    "description": "'ingest_pdf' stores one PDF; 'ingest_directory' stores every PDF in a folder; 'search' retrieves relevant chunks."
                },
                "path": {
                    "type": "string",
                    "description": "Local PDF file path for 'ingest_pdf', or folder path for 'ingest_directory'."
                },
                "recursive": {
                    "type": "boolean",
                    "description": "For 'ingest_directory': also ingest PDFs in subfolders (default true)."
                },
                "query": {
                    "type": "string",
                    "description": "What to look for, in natural language (required when action is 'search')."
                },
                "source": {
                    "type": "string",
                    "description": "Optional PDF path to restrict 'search' to a single ingested document."
                },
                "limit": {
                    "type": "integer",
                    "minimum": 1,
                    "description": "Optional max number of chunks when searching inside a single `source`."
                }
            },
            "required": ["action"]
        })
    }

    async fn call(
        &self,
        _ctx: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        match args.action {
            Action::IngestPdf => self.ingest_pdf(required(&args.path, "path")?).await,
            Action::IngestDirectory => {
                self.ingest_directory(
                    required(&args.path, "path")?,
                    args.recursive.unwrap_or(true),
                )
                .await
            }
            Action::Search => {
                self.search(
                    required(&args.query, "query")?,
                    args.source.as_deref(),
                    args.limit,
                )
                .await
            }
        }
    }
}
