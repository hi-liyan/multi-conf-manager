use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use crate::database::connection::DatabaseManager;
use crate::database::models::{Version, VersionContent};
use crate::utils::helpers::{calculate_file_hash, read_file_with_preview};

const PREVIEW_LIMIT: usize = 1024;

pub struct VersionManager {
    db: DatabaseManager,
}

impl VersionManager {
    pub fn new(db: DatabaseManager) -> Self {
        Self { db }
    }

    pub fn create_version_from_file<P: AsRef<Path>>(
        &self,
        config_id: i64,
        version_name: String,
        file_path: P,
    ) -> Result<i64> {
        let file_path = file_path.as_ref();
        let (content, preview) = read_file_with_preview(file_path, PREVIEW_LIMIT)
            .context("Failed to read file")?;
        
        let content_hash = calculate_file_hash(file_path)
            .context("Failed to calculate file hash")?;
        
        let file_size = content.len() as u64;

        let version = Version::new(
            config_id,
            version_name,
            content_hash,
            preview,
            file_size,
        );

        let version_id = self.db.insert_version(&version)
            .context("Failed to insert version")?;

        let version_content = VersionContent::new(version_id, content);
        self.db.insert_version_content(&version_content)
            .context("Failed to insert version content")?;

        Ok(version_id)
    }

    pub fn apply_version_to_file<P: AsRef<Path>>(
        &self,
        version_id: i64,
        target_file_path: P,
    ) -> Result<()> {
        let version_content = self.db.get_version_content(version_id)
            .context("Failed to get version content")?
            .ok_or_else(|| anyhow::anyhow!("Version content not found"))?;

        let target_file_path = target_file_path.as_ref();
        
        if let Some(parent) = target_file_path.parent() {
            fs::create_dir_all(parent)
                .context("Failed to create parent directories")?;
        }

        fs::write(target_file_path, &version_content.content)
            .context("Failed to write version content to file")?;

        Ok(())
    }

    pub fn get_versions_for_config(&self, config_id: i64) -> Result<Vec<Version>> {
        self.db.get_versions_by_config_id(config_id)
            .context("Failed to get versions for config")
    }

    pub fn delete_version(&self, version_id: i64) -> Result<()> {
        self.db.delete_version(version_id)
            .context("Failed to delete version")
    }

    pub fn get_version_content(&self, version_id: i64) -> Result<Option<VersionContent>> {
        self.db.get_version_content(version_id)
            .context("Failed to get version content")
    }
}