use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Configuration {
    pub id: Option<i64>,
    pub name: String,
    pub file_path: PathBuf,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Configuration {
    pub fn new(name: String, file_path: PathBuf, description: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            name,
            file_path,
            description,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Version {
    pub id: Option<i64>,
    pub config_id: i64,
    pub version_name: String,
    pub content_hash: String,
    pub content_preview: String,
    pub file_size: u64,
    pub created_at: DateTime<Utc>,
}

impl Version {
    pub fn new(
        config_id: i64,
        version_name: String,
        content_hash: String,
        content_preview: String,
        file_size: u64,
    ) -> Self {
        Self {
            id: None,
            config_id,
            version_name,
            content_hash,
            content_preview,
            file_size,
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug)]
pub struct VersionContent {
    pub version_id: i64,
    pub content: Vec<u8>,
}

impl VersionContent {
    pub fn new(version_id: i64, content: Vec<u8>) -> Self {
        Self {
            version_id,
            content,
        }
    }
}