use std::{sync::Arc, time::Duration};

use crossterm::event::{self, Event, KeyEventKind};
use ratatui::DefaultTerminal;
use tokio::sync::mpsc;

use crate::{
    application::services::memory_service::MemoryService,
    config::Config,
    domain::models::agent::NannaiAgent,
    presentation::{
        events::{app_event::AppEvent, screen_action::ScreenAction},
        pages::{chat_page::ChatPage, page::Page},
        state::chat_state::ChatState,
    },
};

pub async fn run(
    mut terminal: DefaultTerminal,
    agent: Arc<NannaiAgent>,
    _memory: Arc<MemoryService>,
    cfg: Config,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut state = ChatState::new();
    let (sender, mut receiver) = mpsc::unbounded_channel::<AppEvent>();
    let mut page = ChatPage::new(agent, sender, cfg);

    loop {
        while let Ok(event) = receiver.try_recv() {
            page.handle_event(event, &mut state);
        }

        terminal.draw(|frame| page.render(frame, &state))?;

        if !event::poll(Duration::from_millis(50))? {
            continue;
        }

        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && matches!(page.handle_key(key, &mut state), ScreenAction::Exit)
        {
            break;
        }
    }

    Ok(())
}
