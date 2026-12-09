use std::io;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};

use crate::domain::error::DomainError;

pub struct FileService;

impl FileService {
    pub fn new() -> Self {
        Self
    }

    pub async fn save_bytes_to_file(&self, data: &[u8], path: &str) -> io::Result<()> {
        let mut file = File::create(path).await?;
        file.write_all(data).await?;
        Ok(())
    }

    pub async fn load_bytes_from_file(&self, path: &str) -> io::Result<Vec<u8>> {
        let mut file = File::open(path).await?;
        let mut contents = vec![];

        file.read_to_end(&mut contents).await?;
        Ok(contents)
    }

    pub async fn read_portion_of_file(
        &self,
        path: &str,
        start: u64,
        end: u64,
    ) -> io::Result<Vec<u8>> {
        let mut file = File::open(path).await?;
        let mut buffer = vec![0; (end - start) as usize];

        file.seek(io::SeekFrom::Start(start)).await?;
        file.read_exact(&mut buffer).await?;

        Ok(buffer)
    }
}
