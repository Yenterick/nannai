use async_trait::async_trait;
use chrono::{DateTime, Utc};
use futures::TryStreamExt;
use mongodb::{
    Collection, Database, IndexModel,
    bson::{self, Document, doc},
    options::ReturnDocument,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::error::DomainError;
use crate::domain::models::message::{Message, MessageRole, ToolCall};
use crate::domain::ports::repositories::message_repository::MessageRepository;

const COLLECTION_NAME: &str = "messages";
const COUNTERS_COLLECTION_NAME: &str = "chat_counters";

#[derive(Debug, Serialize, Deserialize)]
pub struct MongoMessageDoc {
    #[serde(rename = "_id")]
    pub id: bson::Uuid,
    pub chat_id: bson::Uuid,
    pub turn_index: i64,
    pub role: MessageRole,
    pub content: Option<String>,
    pub tool_calls: Vec<ToolCall>,
    pub tool_call_id: Option<String>,
    pub media: Vec<String>,
    pub sent_at: bson::DateTime,
}

impl From<Message> for MongoMessageDoc {
    fn from(m: Message) -> Self {
        Self {
            id: to_bson_uuid(m.id),
            chat_id: to_bson_uuid(m.chat_id),
            turn_index: m.turn_index as i64,
            role: m.role,
            content: m.content,
            tool_calls: m.tool_calls,
            tool_call_id: m.tool_call_id,
            media: m.media,
            sent_at: bson::DateTime::from_millis(m.sent_at.timestamp_millis()),
        }
    }
}

impl TryFrom<MongoMessageDoc> for Message {
    type Error = DomainError;

    fn try_from(d: MongoMessageDoc) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::from_bytes(d.id.bytes()),
            chat_id: Uuid::from_bytes(d.chat_id.bytes()),
            turn_index: u32::try_from(d.turn_index).map_err(internal)?,
            role: d.role,
            content: d.content,
            tool_calls: d.tool_calls,
            tool_call_id: d.tool_call_id,
            media: d.media,
            sent_at: DateTime::<Utc>::from_timestamp_millis(d.sent_at.timestamp_millis())
                .ok_or_else(|| DomainError::Internal("invalid sent_at timestamp".into()))?,
        })
    }
}

fn to_bson_uuid(id: Uuid) -> bson::Uuid {
    bson::Uuid::from_bytes(id.into_bytes())
}

fn internal<E: ToString>(e: E) -> DomainError {
    DomainError::Internal(e.to_string())
}

pub struct MongoMessageRepository {
    collection: Collection<MongoMessageDoc>,
    counters: Collection<Document>,
}

impl MongoMessageRepository {
    pub fn new(db: &Database) -> Self {
        Self {
            collection: db.collection(COLLECTION_NAME),
            counters: db.collection(COUNTERS_COLLECTION_NAME),
        }
    }

    async fn next_turn_index(&self, chat_id: Uuid) -> Result<u32, DomainError> {
        let counter = self
            .counters
            .find_one_and_update(
                doc! { "_id": to_bson_uuid(chat_id) },
                doc! { "$inc": { "seq": 1_i64 } },
            )
            .upsert(true)
            .return_document(ReturnDocument::After)
            .await
            .map_err(internal)?
            .ok_or_else(|| DomainError::Internal("turn counter upsert returned nothing".into()))?;

        let seq = counter.get_i64("seq").map_err(internal)?;
        u32::try_from(seq - 1).map_err(internal)
    }

    pub async fn ensure_indexes(&self) -> Result<(), DomainError> {
        let index = IndexModel::builder()
            .keys(doc! { "chat_id": 1, "turn_index": 1 })
            .build();

        self.collection
            .create_index(index)
            .await
            .map_err(internal)?;
        Ok(())
    }
}

#[async_trait]
impl MessageRepository for MongoMessageRepository {
    async fn find_by_chat_id(
        &self,
        chat_id: Uuid,
        page: usize,
        page_size: usize,
    ) -> Result<Vec<Message>, DomainError> {
        let records_to_skip = page.saturating_sub(1) * page_size;

        let cursor = self
            .collection
            .find(doc! { "chat_id": to_bson_uuid(chat_id) })
            .sort(doc! { "turn_index": 1 })
            .skip(records_to_skip as u64)
            .limit(page_size as i64)
            .await
            .map_err(internal)?;

        let docs: Vec<MongoMessageDoc> = cursor.try_collect().await.map_err(internal)?;

        docs.into_iter().map(Message::try_from).collect()
    }

    async fn count_by_chat_id(&self, chat_id: Uuid) -> Result<usize, DomainError> {
        let total = self
            .collection
            .count_documents(doc! { "chat_id": to_bson_uuid(chat_id) })
            .await
            .map_err(internal)?;

        usize::try_from(total).map_err(internal)
    }

    async fn create(&self, mut message: Message) -> Result<Message, DomainError> {
        message.turn_index = self.next_turn_index(message.chat_id).await?;

        self.collection
            .insert_one(MongoMessageDoc::from(message.clone()))
            .await
            .map_err(internal)?;

        Ok(message)
    }

    async fn delete_by_chat_id(&self, chat_id: Uuid) -> Result<usize, DomainError> {
        let result = self
            .collection
            .delete_many(doc! { "chat_id": to_bson_uuid(chat_id) })
            .await
            .map_err(internal)?;

        self.counters
            .delete_one(doc! { "_id": to_bson_uuid(chat_id) })
            .await
            .map_err(internal)?;

        Ok(result.deleted_count as usize)
    }
}
