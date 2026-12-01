use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Widget},
};

use crate::presentation::{state::app_state::Notice, theme::color_scheme::ColorScheme};

/// Frame around the whole app: name on top, contextual key hints and status at the bottom.
pub struct Outline<'a> {
    hints: &'a [(&'a str, &'a str)],
    notice: Option<&'a Notice>,
}

impl<'a> Outline<'a> {
    pub fn new(hints: &'a [(&'a str, &'a str)], notice: Option<&'a Notice>) -> Self {
        Self { hints, notice }
    }
}

impl Widget for Outline<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut spans = Vec::with_capacity(self.hints.len() * 2 + 1);
        for (key, label) in self.hints {
            spans.push(Span::from(format!(" {key} ")));
            spans.push(
                Span::from(format!("{label} "))
                    .bold()
                    .fg(ColorScheme::DARK_RIFT)
                    .bg(ColorScheme::NEON_VIOLET),
            );
        }
        spans.push(Span::from(" "));

        let mut block = Block::bordered()
            .border_type(BorderType::Plain)
            .fg(ColorScheme::NEON_VIOLET)
            .title(
                Line::from_iter([Span::from(" NANNAI ")])
                    .bold()
                    .fg(ColorScheme::PREPPY_ROSE)
                    .alignment(Alignment::Right),
            )
            .title_bottom(Line::from(spans));

        if let Some(notice) = self.notice {
            let color = if notice.is_error {
                ColorScheme::TRUE_CRIMSON
            } else {
                ColorScheme::DISTINCT_PURPLE
            };
            block = block.title(
                Line::from(format!(" {} ", notice.text))
                    .bold()
                    .fg(color)
                    .alignment(Alignment::Left),
            );
        }

        block.render(area, buf);
    }
}
