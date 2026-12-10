use pdf_oxide::PdfDocument;
use pdf_oxide::converters::ConversionOptions;

use crate::domain::error::DomainError;

#[derive(Default)]
pub struct PdfService;

impl PdfService {
    pub fn read_pdf(&self, path: &str) -> Result<String, DomainError> {
        let doc = PdfDocument::open(path)
            .map_err(|e| DomainError::Internal(format!("Failed to read pdf on {path}: {e}")))?;

        doc.to_markdown_all(&ConversionOptions {
            detect_headings: true,
            ..Default::default()
        })
        .map_err(|e| {
            DomainError::Internal(format!("Failed to convert the pdf {path} to markdown: {e}"))
        })
    }
}
