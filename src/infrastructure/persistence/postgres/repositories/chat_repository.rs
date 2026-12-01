use crate::domain::error::DomainError;
use crate::domain::models::chat::Chat;
use crate::domain::ports::repositories::chat_repository::ChatRepository;
use crate::infrastructure::persistence::postgres::pool::PgPool;
use async_trait::async_trait;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::schema::chats;

#[derive(Queryable, Selectable, Insertable, AsChangeset)]
#[diesel(table_name = chats)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct PgChatRow {
    pub id: Uuid,
    pub title: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<PgChatRow> for Chat {
    fn from(row: PgChatRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct PostgresChatRepository {
    pub pool: PgPool,
}

impl PostgresChatRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl From<Chat> for PgChatRow {
    fn from(chat: Chat) -> Self {
        Self {
            id: chat.id,
            title: chat.title,
            created_at: chat.created_at,
            updated_at: chat.updated_at,
        }
    }
}

fn internal<E: ToString>(e: E) -> DomainError {
    DomainError::Internal(e.to_string())
}

#[async_trait]
impl ChatRepository for PostgresChatRepository {
    async fn select_all(&self, page: usize, page_size: usize) -> Result<Vec<Chat>, DomainError> {
        let records_to_skip = page.saturating_sub(1) * page_size;

        let mut conn = self.pool.get().await.map_err(internal)?;

        let rows = chats::table
            .select(PgChatRow::as_select())
            .order((chats::updated_at.desc(), chats::created_at.desc()))
            .limit(page_size as i64)
            .offset(records_to_skip as i64)
            .load::<PgChatRow>(&mut conn)
            .await
            .map_err(internal)?;

        Ok(rows.into_iter().map(Chat::from).collect())
    }

    async fn count(&self) -> Result<usize, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        let total = chats::table
            .count()
            .get_result::<i64>(&mut conn)
            .await
            .map_err(internal)?;

        usize::try_from(total).map_err(internal)
    }

    async fn create(&self, chat: Chat) -> Result<Chat, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        let row = diesel::insert_into(chats::table)
            .values(PgChatRow::from(chat))
            .returning(PgChatRow::as_returning())
            .get_result::<PgChatRow>(&mut conn)
            .await
            .map_err(internal)?;

        Ok(row.into())
    }

    async fn touch(&self, id: Uuid) -> Result<(), DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        // The `trg_chats_updated_at` trigger also sets NOW() on update.
        diesel::update(chats::table.find(id))
            .set(chats::updated_at.eq(chrono::Utc::now()))
            .execute(&mut conn)
            .await
            .map_err(internal)?;

        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<usize, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        diesel::delete(chats::table.find(id))
            .execute(&mut conn)
            .await
            .map_err(internal)
    }
}
