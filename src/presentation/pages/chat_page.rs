use std::sync::Arc;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
};
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    config::Config,
    domain::models::agent::NannaiAgent,
    presentation::{
        components::{
            agent_message::AgentMessage, chat_box, chat_message::ChatMessage, outline::Outline,
            user_message::UserMessage, user_message_box,
        },
        events::{app_event::AppEvent, screen_action::ScreenAction},
        pages::page::Page,
        state::chat_state::ChatState,
    },
};

pub struct ChatPage {
    agent: Arc<NannaiAgent>,
    sender: UnboundedSender<AppEvent>,
    cfg: Config,
}

impl ChatPage {
    pub fn new(agent: Arc<NannaiAgent>, sender: UnboundedSender<AppEvent>, cfg: Config) -> Self {
        Self { agent, sender, cfg }
    }

    pub fn handle_event(&self, event: AppEvent, state: &mut ChatState) {
        match event {
            AppEvent::Reply(text) => state
                .messages
                .push(ChatMessage::Agent(AgentMessage::new(text))),
            AppEvent::Error(text) => state
                .messages
                .push(ChatMessage::Agent(AgentMessage::error(text))),
        }
    }
}

impl Page for ChatPage {
    type State = ChatState;

    fn render(&self, frame: &mut Frame, state: &ChatState) {
        let [complete] = Layout::horizontal([Constraint::Fill(1)]).areas(frame.area());

        frame.render_widget(Outline, complete);

        let [chat_area, input_area] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(3)])
                .margin(1)
                .areas(complete);

        chat_box::render(frame, chat_area, &state.messages, &self.cfg);
        user_message_box::render(frame, input_area, &state.input);
    }

    fn handle_key(&mut self, key: KeyEvent, state: &mut ChatState) -> ScreenAction {
        match (key.code, key.modifiers) {
            (KeyCode::Char('q'), KeyModifiers::CONTROL) | (KeyCode::Esc, _) => {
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
                state
                    .messages
                    .push(ChatMessage::User(UserMessage::new(content.clone())));

                let sender = self.sender.clone();
                let agent = self.agent.clone();
                let chat_id = state.chat_id;

                tokio::spawn(async move {
                    let event = match agent.handle_input(chat_id, &content).await {
                        Ok(reply) => AppEvent::Reply(reply),
                        Err(err) => AppEvent::Error(err.to_string()),
                    };
                    let _ = sender.send(event);
                });
            }
            _ => {}
        }

        ScreenAction::None
    }
}
