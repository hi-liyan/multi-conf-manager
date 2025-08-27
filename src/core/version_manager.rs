use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use crate::storage::json_storage::JsonStorage;
use crate::storage::models::{Version, Configuration};
use crate::utils::helpers::{calculate_file_hash, read_file_with_preview};

const PREVIEW_LIMIT: usize = 1024;

pub struct VersionManager {
    storage: JsonStorage,
}

impl VersionManager {
    pub fn new() -> Result<Self> {
        let storage = JsonStorage::new()?;
        Ok(Self { storage })
    }

    pub fn create_version_from_file<P: AsRef<Path>>(
        &self,
        config: &mut Configuration,
        version_name: String,
        file_path: P,
    ) -> Result<String> {
        let file_path = file_path.as_ref();
        let (content, preview) = read_file_with_preview(file_path, PREVIEW_LIMIT)
            .context("Failed to read file")?;
        
        let content_hash = calculate_file_hash(file_path)
            .context("Failed to calculate file hash")?;
        
        let file_size = content.len() as u64;

        let version = Version::new(
            version_name,
            content_hash,
            preview,
            file_size,
        );

        let version_id = version.id.clone();

        // 保存版本内容
        self.storage.save_version_content(&version_id, &content)
            .context("Failed to save version content")?;

        // 添加版本到配置
        config.add_version(version);

        Ok(version_id)
    }

    pub fn apply_version_to_file<P: AsRef<Path>>(
        &self,
        version_id: &str,
        target_file_path: P,
    ) -> Result<()> {
        let content = self.storage.load_version_content(version_id)
            .context("Failed to load version content")?;

        let target_file_path = target_file_path.as_ref();
        
        // 创建备份
        if target_file_path.exists() {
            let _ = self.storage.create_backup(target_file_path);
        }

        // 确保父目录存在
        if let Some(parent) = target_file_path.parent() {
            fs::create_dir_all(parent)
                .context("Failed to create parent directories")?;
        }

        // 写入版本内容
        fs::write(target_file_path, &content)
            .context("Failed to write version content to file")?;

        Ok(())
    }

    pub fn get_version_content(&self, version_id: &str) -> Result<Vec<u8>> {
        self.storage.load_version_content(version_id)
            .context("Failed to get version content")
    }

    pub fn delete_version(&self, version_id: &str) -> Result<()> {
        self.storage.delete_version_content(version_id)
            .context("Failed to delete version")
    }

    pub fn create_version_from_content(
        &self,
        config: &mut Configuration,
        version_name: String,
        content: &[u8],
    ) -> Result<String> {
        use sha2::{Digest, Sha256};
        
        let mut hasher = Sha256::new();
        hasher.update(content);
        let content_hash = format!("{:x}", hasher.finalize());
        
        let preview = if content.len() > PREVIEW_LIMIT {
            format!("{}...", String::from_utf8_lossy(&content[..PREVIEW_LIMIT]))
        } else {
            String::from_utf8_lossy(content).to_string()
        };

        let version = Version::new(
            version_name,
            content_hash,
            preview,
            content.len() as u64,
        );

        let version_id = version.id.clone();

        // 保存版本内容
        self.storage.save_version_content(&version_id, content)
            .context("Failed to save version content")?;

        // 添加版本到配置
        config.add_version(version);

        Ok(version_id)
    }
}