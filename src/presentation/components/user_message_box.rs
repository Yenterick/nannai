use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, Paragraph},
};

pub fn render(frame: &mut Frame, area: Rect, input: &str) {
    let widget = Paragraph::new(input).block(Block::bordered().title(" message "));
    frame.render_widget(widget, area);

    let cursor_x = (area.x + 1 + input.chars().count() as u16).min(area.right().saturating_sub(2));
    frame.set_cursor_position((cursor_x, area.y + 1));
}
