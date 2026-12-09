pub struct ChatHistoryState {
    pub scroll: u16,
    pub at_top: bool,
    pub viewport_height: u16,
}

impl ChatHistoryState {
    pub fn new() -> Self {
        Self {
            scroll: 0,
            at_top: true,
            viewport_height: 0,
        }
    }
}
