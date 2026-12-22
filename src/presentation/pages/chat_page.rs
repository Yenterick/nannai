use std::sync::Arc;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
};
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    domain::models::agent::NannaiAgent,
    presentation::{
        components::{agent_message, chat_box, user_message, user_message_box},
        events::{app_event::AppEvent, screen_action::ScreenAction},
        pages::page::Page,
        state::chat_state::ChatState,
    },
};

pub struct ChatPage {
    agent: Arc<NannaiAgent>,
    sender: UnboundedSender<AppEvent>,
}

impl ChatPage {
    pub fn new(agent: Arc<NannaiAgent>, sender: UnboundedSender<AppEvent>) -> Self {
        Self { agent, sender }
    }

    pub fn handle_event(&self, event: AppEvent, state: &mut ChatState) {
        match event {
            AppEvent::Reply(text) => state.messages.push(agent_message::format(&text)),
        }
    }
}

impl Page for ChatPage {
    type State = ChatState;

    fn render(&self, frame: &mut Frame, state: &ChatState) {
        let [chat_area, input_area] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(3)])
                .margin(1)
                .areas(frame.area());

        chat_box::render(frame, chat_area, &state.messages);
        user_message_box::render(frame, input_area, &state.input);
    }

    fn handle_key(&mut self, key: KeyEvent, state: &mut ChatState) -> ScreenAction {
        match (key.code, key.modifiers) {
            (KeyCode::Char('c' | 'q'), KeyModifiers::CONTROL) | (KeyCode::Esc, _) => {
                return ScreenAction::Exit;
            }
            (KeyCode::Backspace, _) => {
                state.input.pop();
            }
            (KeyCode::Char(c), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
                state.input.push(c);
            }
            (KeyCode::Enter, _) => {
                let content = state.input.trim().to_string();
                if content.is_empty() {
                    return ScreenAction::None;
                }
                state.input.clear();
                state.messages.push(user_message::format(&content));

                let sender = self.sender.clone();
                let agent = self.agent.clone();
                let chat_id = state.chat_id;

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

        ScreenAction::None
    }
}
