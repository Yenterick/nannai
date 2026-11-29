use color_eyre::eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    style::Stylize,
    widgets::{Block, StatefulWidget, Widget},
};
use std::{sync::Arc, time::Duration};
use tokio::sync::mpsc;

use crate::{
    domain::models::{
        agent::NannaiAgent,
        message::{Message, MessageRole},
    },
    presentation::{
        components::{chat_history::ChatHistory, message_input::MessageInput, outline::Outline},
        state::app_state::{AppState, ChatEntry},
        theme::color_scheme::ColorScheme,
    },
};

pub async fn run(
    mut terminal: DefaultTerminal,
    agent: Arc<NannaiAgent>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut app_state = AppState::new();
    let (sender, mut receiver) = mpsc::unbounded_channel::<ChatEntry>();

    loop {
        while let Ok(entry) = receiver.try_recv() {
            if matches!(entry, ChatEntry::Message(_)) {
                app_state.turn_index += 1;
            }
            app_state.entries.push(entry);
            app_state.waiting = false;
        }

        terminal.draw(|frame: &mut Frame<'_>| render(frame, &mut app_state))?;

        if !event::poll(Duration::from_millis(50))? {
            continue;
        }

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match (key.code, key.modifiers) {
                (KeyCode::Char('q'), KeyModifiers::CONTROL) => break,

                (KeyCode::Enter, _) => {
                    let content = app_state.input.trim().to_string();

                    if content.is_empty() || app_state.waiting {
                        continue;
                    }

                    app_state.input.clear();
                    let chat_id = app_state.chat_id;
                    app_state.entries.push(ChatEntry::Message(Message::new(
                        chat_id,
                        app_state.turn_index,
                        MessageRole::User,
                        content.clone(),
                    )));
                    app_state.turn_index += 1;
                    let turn_index = app_state.turn_index;
                    app_state.chat_history_state.scroll = 0;
                    app_state.waiting = true;

                    let agent = agent.clone();
                    let sender = sender.clone();

                    tokio::spawn(async move {
                        let entry = match agent.handle_input(chat_id, &content).await {
                            Ok(response) => ChatEntry::Message(Message::new(
                                chat_id,
                                turn_index,
                                MessageRole::Assistant,
                                response,
                            )),
                            Err(error) => ChatEntry::Error(error.to_string()),
                        };

                        let _ = sender.send(entry);
                    });
                }

                (KeyCode::Backspace, _) => {
                    app_state.input.pop();
                }

                (KeyCode::Up, _) => {
                    app_state.chat_history_state.scroll =
                        app_state.chat_history_state.scroll.saturating_add(1);
                }

                (KeyCode::Down, _) => {
                    app_state.chat_history_state.scroll =
                        app_state.chat_history_state.scroll.saturating_sub(1);
                }

                (KeyCode::Char(character), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
                    app_state.input.push(character);
                }

                _ => {}
            }
        }
    }

    Ok(())
}

fn render(frame: &mut Frame, app_state: &mut AppState) {
    let [complete] = Layout::horizontal([Constraint::Fill(1)]).areas(frame.area());

    let [content] = Layout::horizontal([Constraint::Fill(1)])
        .margin(1)
        .areas(complete);

    let [history_area, _, input_area] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(3),
    ])
    .horizontal_margin(1)
    .areas(content);

    Block::new()
        .bg(ColorScheme::DARK_RIFT)
        .render(complete, frame.buffer_mut());

    Outline.render(complete, frame.buffer_mut());

    ChatHistory::new(&app_state.entries, app_state.waiting).render(
        history_area,
        frame.buffer_mut(),
        &mut app_state.chat_history_state,
    );

    let message_input = MessageInput::new(&app_state.input, app_state.waiting);

    if !app_state.waiting {
        frame.set_cursor_position(message_input.cursor_position(input_area));
    }

    message_input.render(input_area, frame.buffer_mut());
}
