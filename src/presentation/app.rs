use std::{sync::Arc, time::Duration};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    widgets::{Block, Paragraph},
};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::{
    application::services::memory_service::MemoryService, domain::models::agent::NannaiAgent,
};

/// Events sent from background tasks back to the UI loop.
enum AppEvent {
    Reply(String),
}

struct App {
    input: String,
    messages: Vec<String>,
    chat_id: Uuid,
}

impl App {
    fn new() -> Self {
        Self {
            input: String::new(),
            messages: Vec::new(),
            chat_id: Uuid::new_v4(),
        }
    }
}

pub async fn run(
    mut terminal: DefaultTerminal,
    agent: Arc<NannaiAgent>,
    _memory: Arc<MemoryService>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new();
    let (sender, mut receiver) = mpsc::unbounded_channel::<AppEvent>();

    loop {
        // Drain any events background tasks have sent us.
        while let Ok(event) = receiver.try_recv() {
            match event {
                AppEvent::Reply(text) => app.messages.push(format!("nannai: {text}")),
            }
        }

        terminal.draw(|frame| render(frame, &app))?;

        if !event::poll(Duration::from_millis(50))? {
            continue;
        }

        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && !handle_key(&mut app, &sender, &agent, key)
        {
            break;
        }
    }

    // Keep the sender alive for as long as the receiver loop is running.
    drop(sender);

    Ok(())
}

fn handle_key(
    app: &mut App,
    sender: &mpsc::UnboundedSender<AppEvent>,
    agent: &Arc<NannaiAgent>,
    key: KeyEvent,
) -> bool {
    match (key.code, key.modifiers) {
        (KeyCode::Char('c' | 'q'), KeyModifiers::CONTROL) | (KeyCode::Esc, _) => return false,
        (KeyCode::Backspace, _) => {
            app.input.pop();
        }
        (KeyCode::Char(c), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
            app.input.push(c);
        }
        (KeyCode::Enter, _) => {
            let content = app.input.trim().to_string();
            if content.is_empty() {
                return true;
            }
            app.input.clear();
            app.messages.push(format!("you: {content}"));

            let sender = sender.clone();
            let agent = agent.clone();
            let chat_id = app.chat_id;

            tokio::spawn(async move {
                let text = match agent.handle_input(chat_id, &content).await {
                    Ok(reply) => reply,
                    Err(err) => format!("error: {err}"),
                };
                let _ = sender.send(AppEvent::Reply(text));
            });
        }
        _ => {}
    }

    true
}

fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let [chat_area, input_area] = Layout::vertical([Constraint::Fill(1), Constraint::Length(3)])
        .margin(1)
        .areas(area);

    let chat = Paragraph::new(app.messages.join("\n")).block(Block::bordered().title(" chat "));
    frame.render_widget(chat, chat_area);

    let input = Paragraph::new(app.input.as_str()).block(Block::bordered().title(" message "));
    frame.render_widget(input, input_area);

    let cursor_x = (input_area.x + 1 + app.input.chars().count() as u16)
        .min(input_area.right().saturating_sub(2));
    frame.set_cursor_position((cursor_x, input_area.y + 1));
}
