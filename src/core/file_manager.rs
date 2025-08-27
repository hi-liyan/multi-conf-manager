use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub struct FileManager;

impl FileManager {
    pub fn new() -> Self {
        Self
    }

    pub fn backup_file<P: AsRef<Path>>(&self, file_path: P) -> Result<PathBuf> {
        let file_path = file_path.as_ref();
        let backup_path = self.generate_backup_path(file_path)?;
        
        fs::copy(file_path, &backup_path)
            .context("Failed to create backup")?;
            
        Ok(backup_path)
    }

    pub fn restore_from_backup<P: AsRef<Path>, Q: AsRef<Path>>(
        &self,
        backup_path: P,
        target_path: Q,
    ) -> Result<()> {
        fs::copy(backup_path.as_ref(), target_path.as_ref())
            .context("Failed to restore from backup")?;
        
        fs::remove_file(backup_path.as_ref())
            .context("Failed to remove backup file")?;
            
        Ok(())
    }

    pub fn read_file<P: AsRef<Path>>(&self, file_path: P) -> Result<Vec<u8>> {
        fs::read(file_path.as_ref())
            .context("Failed to read file")
    }

    pub fn write_file<P: AsRef<Path>>(&self, file_path: P, content: &[u8]) -> Result<()> {
        let file_path = file_path.as_ref();
        
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)
                .context("Failed to create parent directories")?;
        }

        fs::write(file_path, content)
            .context("Failed to write file")
    }

    pub fn file_exists<P: AsRef<Path>>(&self, file_path: P) -> bool {
        file_path.as_ref().exists()
    }

    pub fn get_file_size<P: AsRef<Path>>(&self, file_path: P) -> Result<u64> {
        let metadata = fs::metadata(file_path.as_ref())
            .context("Failed to get file metadata")?;
        Ok(metadata.len())
    }

    fn generate_backup_path<P: AsRef<Path>>(&self, file_path: P) -> Result<PathBuf> {
        let file_path = file_path.as_ref();
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        
        let file_name = file_path.file_name()
            .ok_or_else(|| anyhow::anyhow!("Invalid file path"))?;
            
        let backup_name = format!(
            "{}.backup_{}",
            file_name.to_string_lossy(),
            timestamp
        );
        
        let mut backup_path = file_path.to_path_buf();
        backup_path.set_file_name(backup_name);
        
        Ok(backup_path)
    }
}