use crate::domain::error::DomainError;
use crate::domain::models::knowledge_chunk::KnowledgeChunk;
use crate::domain::ports::repositories::knowledge_repository::KnowledgeRepository;
use crate::infrastructure::persistence::postgres::pool::PgPool;
use crate::schema::knowledge_chunks;
use async_trait::async_trait;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use pgvector::{Vector, VectorExpressionMethods};
use uuid::Uuid;

const DEFAULT_SIMILARITY_LIMIT: i64 = 5;

#[derive(Queryable, Selectable, Insertable, AsChangeset)]
#[diesel(table_name = knowledge_chunks)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct PgKnowledgeChunkRow {
    pub id: Uuid,
    pub source: String,
    pub content: String,
    pub embedding: Vector,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<PgKnowledgeChunkRow> for KnowledgeChunk {
    fn from(row: PgKnowledgeChunkRow) -> Self {
        Self {
            id: row.id,
            source: row.source,
            content: row.content,
            embedding: row.embedding.to_vec(),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl From<KnowledgeChunk> for PgKnowledgeChunkRow {
    fn from(chunk: KnowledgeChunk) -> Self {
        Self {
            id: chunk.id,
            source: chunk.source,
            content: chunk.content,
            embedding: Vector::from(chunk.embedding),
            created_at: chunk.created_at,
            updated_at: chunk.updated_at,
        }
    }
}

pub struct PostgresKnowledgeRepository {
    pub pool: PgPool,
}

impl PostgresKnowledgeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn internal<E: ToString>(e: E) -> DomainError {
    DomainError::Internal(e.to_string())
}

#[async_trait]
impl KnowledgeRepository for PostgresKnowledgeRepository {
    async fn select_all(
        &self,
        page: usize,
        page_size: usize,
    ) -> Result<Vec<KnowledgeChunk>, DomainError> {
        let records_to_skip = page.saturating_sub(1) * page_size;

        let mut conn = self.pool.get().await.map_err(internal)?;

        let rows = knowledge_chunks::table
            .select(PgKnowledgeChunkRow::as_select())
            .order(knowledge_chunks::created_at.desc())
            .limit(page_size as i64)
            .offset(records_to_skip as i64)
            .load::<PgKnowledgeChunkRow>(&mut conn)
            .await
            .map_err(internal)?;

        Ok(rows.into_iter().map(KnowledgeChunk::from).collect())
    }

    async fn create(&self, knowledge_chunk: KnowledgeChunk) -> Result<KnowledgeChunk, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        let row = diesel::insert_into(knowledge_chunks::table)
            .values(PgKnowledgeChunkRow::from(knowledge_chunk))
            .returning(PgKnowledgeChunkRow::as_returning())
            .get_result::<PgKnowledgeChunkRow>(&mut conn)
            .await
            .map_err(internal)?;

        Ok(row.into())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<KnowledgeChunk>, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        let row = knowledge_chunks::table
            .find(id)
            .select(PgKnowledgeChunkRow::as_select())
            .first::<PgKnowledgeChunkRow>(&mut conn)
            .await
            .optional()
            .map_err(internal)?;

        Ok(row.map(KnowledgeChunk::from))
    }

    async fn search_similar(
        &self,
        query_embedding: Vec<f32>,
    ) -> Result<Vec<KnowledgeChunk>, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        let rows = knowledge_chunks::table
            .select(PgKnowledgeChunkRow::as_select())
            .order(knowledge_chunks::embedding.cosine_distance(Vector::from(query_embedding)))
            .limit(DEFAULT_SIMILARITY_LIMIT)
            .load::<PgKnowledgeChunkRow>(&mut conn)
            .await
            .map_err(internal)?;

        Ok(rows.into_iter().map(KnowledgeChunk::from).collect())
    }

    async fn search_in_document(
        &self,
        source: &str,
        query_embedding: Vec<f32>,
        limit: i64,
    ) -> Result<Vec<KnowledgeChunk>, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        let rows = knowledge_chunks::table
            .filter(knowledge_chunks::source.eq(source))
            .select(PgKnowledgeChunkRow::as_select())
            .order(knowledge_chunks::embedding.cosine_distance(Vector::from(query_embedding)))
            .limit(limit)
            .load::<PgKnowledgeChunkRow>(&mut conn)
            .await
            .map_err(internal)?;

        Ok(rows.into_iter().map(KnowledgeChunk::from).collect())
    }

    async fn delete(&self, id: Uuid) -> Result<usize, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        diesel::delete(knowledge_chunks::table.find(id))
            .execute(&mut conn)
            .await
            .map_err(internal)
    }

    async fn delete_by_source(&self, source: &str) -> Result<usize, DomainError> {
        let mut conn = self.pool.get().await.map_err(internal)?;

        diesel::delete(knowledge_chunks::table.filter(knowledge_chunks::source.eq(source)))
            .execute(&mut conn)
            .await
            .map_err(internal)
    }
}
