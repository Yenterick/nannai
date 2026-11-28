use crate::domain::ports::{LlmProvider, MemoryStore};
use std::sync::Arc;

pub struct NannaiAgent {
    llm: Arc<dyn LlmProvider>,
    memory: Arc<dyn MemoryStore>,
    history_window: usize,
}

impl NannaiAgent {
    pub fn new(
        llm: Arc<dyn LlmProvider>,
        memory: Arc<dyn MemoryStore>,
        history_window: usize,
    ) -> Self {
        Self {
            llm,
            memory,
            history_window,
        }
    }

    pub fn handle_input() -> Result<String, String> {
        Ok(String::from("hello world!"))
    }
}
