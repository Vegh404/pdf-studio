//! Storage privat untuk file job.

use std::path::Path;

use crate::errors::AppError;

/// Membuat root storage bila perlu dan memastikan direktori itu bisa ditulis.
pub async fn prepare_root(root: &Path) -> Result<(), AppError> {
    let failed = |error: std::io::Error| AppError::Internal(format!("storage root: {error}"));
    tokio::fs::create_dir_all(root).await.map_err(failed)?;
    let probe = root.join(format!(".write-check-{}", uuid::Uuid::new_v4()));
    tokio::fs::write(&probe, b"").await.map_err(failed)?;
    tokio::fs::remove_file(&probe).await.map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn creates_root_and_leaves_it_empty() {
        let root = std::env::temp_dir().join(format!("pdf-studio-{}", uuid::Uuid::new_v4()));
        prepare_root(&root).await.unwrap();
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
        std::fs::remove_dir(&root).unwrap();
    }
}
