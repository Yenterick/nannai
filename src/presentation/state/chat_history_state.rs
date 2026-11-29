pub struct ChatHistoryState {
    pub scroll: u16,
}

impl ChatHistoryState {
    pub fn new() -> Self {
        Self { scroll: 0 }
    }
}
