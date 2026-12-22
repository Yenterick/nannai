use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, Paragraph, Wrap},
};

pub fn render(frame: &mut Frame, area: Rect, messages: &[String]) {
    let widget = Paragraph::new(messages.join("\n"))
        .block(Block::bordered().title(" chat "))
        .wrap(Wrap { trim: true });
    frame.render_widget(widget, area);
}
