use crate::domain::models::chat::Chat;
use crate::domain::models::message::{Message, MessageRole};
use crate::domain::models::page::Page;
use crate::domain::ports::repositories::chat_repository::ChatRepository;
use crate::domain::ports::repositories::message_repository::MessageRepository;
use crate::domain::{error::DomainError, ports::cache::CachePort};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

impl From<serde_json::Error> for DomainError {
    fn from(err: serde_json::Error) -> Self {
        DomainError::Serialization(err.to_string())
    }
}
pub struct MemoryService {
    pub cache_conn: Arc<dyn CachePort>,
    pub chat_repository: Arc<dyn ChatRepository>,
    pub message_repository: Arc<dyn MessageRepository>,
    pub session_ttl: Duration,
}

impl MemoryService {
    pub fn new(
        cache_conn: Arc<dyn CachePort>,
        chat_repository: Arc<dyn ChatRepository>,
        message_repository: Arc<dyn MessageRepository>,
        session_ttl: Duration,
    ) -> Self {
        Self {
            cache_conn,
            chat_repository,
            message_repository,
            session_ttl,
        }
    }

    pub async fn append_message(
        &self,
        session_id: Uuid,
        role: &str,
        content: &str,
    ) -> Result<Message, DomainError> {
        let payload = json!({
            "role": role,
            "content": content,
        })
        .to_string();

        self.cache_conn
            .push_list(
                &format!("chat:history:{session_id}"),
                &payload,
                Some(self.session_ttl),
            )
            .await?;

        let message = self
            .message_repository
            .create(Message::new(session_id, MessageRole::from(role), content))
            .await?;

        self.chat_repository.touch(session_id).await?;

        Ok(message)
    }

    pub async fn get_recent_history(
        &self,
        session_id: Uuid,
        limit: isize,
    ) -> Result<Vec<Value>, DomainError> {
        let raw_messages = self
            .cache_conn
            .get_list(&format!("chat:history:{session_id}"), -limit, -1)
            .await?;

        if raw_messages.is_empty() {
            return self.history_from_store(session_id, limit.max(0) as usize).await;
        }

        let parsed = raw_messages
            .into_iter()
            .map(|raw| serde_json::from_str::<Value>(&raw))
            .collect::<Result<Vec<Value>, _>>()?;

        Ok(parsed)
    }

    /// Rebuilds the LLM context from the message store when the cached session
    /// expired, so reopening an old chat keeps its context.
    async fn history_from_store(
        &self,
        chat_id: Uuid,
        limit: usize,
    ) -> Result<Vec<Value>, DomainError> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let total = self.message_repository.count_by_chat_id(chat_id).await?;
        if total == 0 {
            return Ok(Vec::new());
        }

        // Pages are 1-based from the oldest message; the last one may be partial,
        // so read the last two pages and keep the newest `limit` messages.
        let last_page = total.div_ceil(limit);
        let mut messages = Vec::new();
        if last_page > 1 {
            messages.extend(
                self.message_repository
                    .find_by_chat_id(chat_id, last_page - 1, limit)
                    .await?,
            );
        }
        messages.extend(
            self.message_repository
                .find_by_chat_id(chat_id, last_page, limit)
                .await?,
        );

        let skip = messages.len().saturating_sub(limit);
        Ok(messages
            .into_iter()
            .skip(skip)
            .filter_map(|message| {
                let role = serde_json::to_value(&message.role).ok()?;
                Some(json!({ "role": role, "content": message.content? }))
            })
            .collect())
    }

    pub async fn create_chat(&self, title: &str) -> Result<Chat, DomainError> {
        self.chat_repository
            .create(Chat::new(title.to_owned()))
            .await
    }

    pub async fn delete_chat(&self, chat_id: Uuid) -> Result<usize, DomainError> {
        self.message_repository.delete_by_chat_id(chat_id).await?;
        self.cache_conn
            .delete(&format!("chat:history:{chat_id}"))
            .await?;
        self.chat_repository.delete(chat_id).await
    }

    pub async fn load_chats(&self, page: usize, page_size: usize) -> Result<Page<Chat>, DomainError> {
        let total = self.chat_repository.count().await?;
        let items = self.chat_repository.select_all(page, page_size).await?;

        Ok(Page {
            items,
            page,
            page_size,
            total,
        })
    }

    pub async fn count_chat_messages(&self, chat_id: Uuid) -> Result<usize, DomainError> {
        self.message_repository.count_by_chat_id(chat_id).await
    }

    pub async fn load_chat_messages(
        &self,
        chat_id: Uuid,
        page: usize,
        page_size: usize,
    ) -> Result<Page<Message>, DomainError> {
        let total = self.message_repository.count_by_chat_id(chat_id).await?;
        let items = self
            .message_repository
            .find_by_chat_id(chat_id, page, page_size)
            .await?;

        Ok(Page {
            items,
            page,
            page_size,
            total,
        })
    }
}
