use crossterm::event::KeyEvent;
use ratatui::Frame;

use crate::presentation::events::screen_action::ScreenAction;

pub trait Page {
    type State;

    fn render(&self, frame: &mut Frame, state: &Self::State);

    fn handle_key(&mut self, key: KeyEvent, state: &mut Self::State) -> ScreenAction;
}
