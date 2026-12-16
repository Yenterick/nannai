use crate::domain::error::DomainError;
use crate::domain::models::semantic_memory::SemanticMemory;
use crate::domain::ports::repositories::semantic_repository::SemanticRepository;
use crate::infrastructure::persistence::postgres::pool::PgPool;
use async_trait::async_trait;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::schema::semantic_memory;

#[derive(Queryable, Selectable, Insertable, AsChangeset)]
#[diesel(table_name = semantic_memory)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct PgSemanticRow {
    pub id: Uuid,
    pub content: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<PgSemanticRow> for SemanticMemory {
    fn from(row: PgSemanticRow) -> Self {
        Self {
            id: row.id,
            content: row.content,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct PostgresSemanticRepository {
    pub pool: PgPool,
}

impl PostgresSemanticRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl From<SemanticMemory> for PgSemanticRow {
    fn from(semantic_memory: SemanticMemory) -> Self {
        Self {
            id: semantic_memory.id,
            content: semantic_memory.content,
            created_at: semantic_memory.created_at,
            updated_at: semantic_memory.updated_at,
        }
    }
}

fn internal<E: ToString>(e: E) -> DomainError {
    DomainError::Internal(e.to_string())
}

#[async_trait]
impl SemanticRepository for PostgresSemanticRepository {
    async fn select_all(
        &self,
        page: usize,
        page_size: usize,
    ) -> Result<Vec<SemanticMemory>, DomainError> {
        let records_to_skip = page.saturating_sub(1) * page_size;

        let mut conn = self.pool.get().await.map_err(internal)?;

        let rows = semantic_memory::table
            .select(PgSemanticRow::as_select())
            .order((
                semantic_memory::updated_at.desc(),
                semantic_memory::created_at.desc(),
            ))
            .limit(page_size as i64)
            .offset(records_to_skip as i64)
            .load::<PgSemanticRow>(&mut conn)
            .await
            .map_err(internal)?;

        Ok(rows.into_iter().map(SemanticMemory::from).collect())
    }

    async fn count(&self) -> Result<usize, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        let total = semantic_memory::table
            .count()
            .get_result::<i64>(&mut conn)
            .await
            .map_err(internal)?;

        usize::try_from(total).map_err(internal)
    }

    async fn create(&self, semantic_memory: SemanticMemory) -> Result<SemanticMemory, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        let row = diesel::insert_into(semantic_memory::table)
            .values(PgSemanticRow::from(semantic_memory))
            .returning(PgSemanticRow::as_returning())
            .get_result::<PgSemanticRow>(&mut conn)
            .await
            .map_err(internal)?;

        Ok(row.into())
    }

    async fn delete(&self, id: Uuid) -> Result<usize, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        diesel::delete(semantic_memory::table.find(id))
            .execute(&mut conn)
            .await
            .map_err(internal)
    }
}
