use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Widget},
};

use crate::presentation::theme::color_scheme::ColorScheme;

pub struct Outline;

impl Widget for Outline {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Block::bordered()
            .border_type(BorderType::Plain)
            .fg(ColorScheme::PREPPY_ROSE)
            .title_bottom(Line::from_iter([
                Span::from(" ^q "),
                Span::from("exit ")
                    .bold()
                    .fg(ColorScheme::POWER_OUTAGE)
                    .bg(ColorScheme::PREPPY_ROSE),
                Span::from(" / "),
                Span::from("commands ")
                    .bold()
                    .fg(ColorScheme::POWER_OUTAGE)
                    .bg(ColorScheme::PREPPY_ROSE),
                Span::from(" ↵ "),
                Span::from("send ")
                    .bold()
                    .fg(ColorScheme::POWER_OUTAGE)
                    .bg(ColorScheme::PREPPY_ROSE),
                Span::from(" "),
            ]))
            .render(area, buf);
    }
}
