pub struct ChatHistoryState {
    /// Lines scrolled up from the bottom of the history.
    pub scroll: u16,
    /// Set during render: true when the view is scrolled all the way to the top.
    pub at_top: bool,
    /// Set during render: height of the visible history area.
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
