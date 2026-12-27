use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{Block, Borders, Paragraph, Widget},
};

use crate::presentation::theme::color_scheme::ColorScheme;

pub fn render(frame: &mut Frame, area: Rect, input: &str) {
    let [message_box] = Layout::horizontal([Constraint::Fill(1)])
        .horizontal_margin(1)
        .areas(area);

    let widget = Paragraph::new(format!(" ➤ {input}")).block(
        Block::bordered()
            .borders(Borders::TOP | Borders::BOTTOM)
            .style(Style::default().fg(ColorScheme::NEON_VIOLET)),
    );

    widget.render(message_box, frame.buffer_mut());

    let cursor_x = (message_box.x + 3 + input.chars().count() as u16)
        .min(message_box.right().saturating_sub(1));
    frame.set_cursor_position((cursor_x, message_box.y + 1));
}
