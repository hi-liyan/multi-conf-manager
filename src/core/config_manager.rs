use anyhow::{Context, Result};
use std::path::PathBuf;

use crate::database::connection::DatabaseManager;
use crate::database::models::Configuration;
use crate::utils::helpers::validate_file_path;

pub struct ConfigManager {
    db: DatabaseManager,
}

impl ConfigManager {
    pub fn new(db: DatabaseManager) -> Self {
        Self { db }
    }

    pub fn add_configuration(
        &self,
        name: String,
        file_path: PathBuf,
        description: Option<String>,
    ) -> Result<i64> {
        if !validate_file_path(&file_path) {
            return Err(anyhow::anyhow!("Invalid file path: {:?}", file_path));
        }

        let config = Configuration::new(name, file_path, description);
        self.db.insert_configuration(&config)
            .context("Failed to add configuration")
    }

    pub fn get_all_configurations(&self) -> Result<Vec<Configuration>> {
        self.db.get_all_configurations()
            .context("Failed to get configurations")
    }

    pub fn get_configuration(&self, id: i64) -> Result<Option<Configuration>> {
        self.db.get_configuration_by_id(id)
            .context("Failed to get configuration")
    }

    pub fn delete_configuration(&self, id: i64) -> Result<()> {
        self.db.delete_configuration(id)
            .context("Failed to delete configuration")
    }

    pub fn update_configuration_timestamp(&self, id: i64) -> Result<()> {
        Ok(())
    }
}