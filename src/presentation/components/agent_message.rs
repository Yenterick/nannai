use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Paragraph, Widget, Wrap},
};

use crate::presentation::theme::color_scheme::ColorScheme;

pub struct AgentMessage {
    content: String,
    is_error: bool,
}

impl AgentMessage {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            is_error: false,
        }
    }

    pub fn error(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            is_error: true,
        }
    }

    pub fn height(&self, width: u16) -> u16 {
        self.paragraph().line_count(width) as u16
    }

    fn paragraph(&self) -> Paragraph<'_> {
        let (label, color) = if self.is_error {
            ("error: ", ColorScheme::TRUE_CRIMSON)
        } else {
            ("nannai: ", ColorScheme::PREPPY_ROSE)
        };
        let label = Span::styled(label, Style::new().fg(color));
        Paragraph::new(Line::from(vec![label, Span::raw(self.content.as_str())]))
            .wrap(Wrap { trim: false })
    }
}

impl Widget for &AgentMessage {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.paragraph().render(area, buf);
    }
}
