use anyhow::{Context, Result};
use chrono::{DateTime, TimeZone, Utc};
use rusqlite::{params, Connection, Row};
use std::path::Path;

use crate::database::models::{Configuration, Version, VersionContent};

pub struct DatabaseManager {
    conn: Connection,
}

impl DatabaseManager {
    pub fn new<P: AsRef<Path>>(database_path: P) -> Result<Self> {
        let conn = Connection::open(database_path)
            .context("Failed to open database connection")?;
        
        Ok(Self { conn })
    }

    pub fn run_migrations(&self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS configurations (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                file_path TEXT NOT NULL UNIQUE,
                description TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        ).context("Failed to create configurations table")?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS versions (
                id INTEGER PRIMARY KEY,
                config_id INTEGER NOT NULL,
                version_name TEXT NOT NULL,
                content_hash TEXT NOT NULL,
                content_preview TEXT,
                file_size INTEGER,
                created_at TEXT NOT NULL,
                FOREIGN KEY (config_id) REFERENCES configurations(id)
            )",
            [],
        ).context("Failed to create versions table")?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS version_contents (
                version_id INTEGER PRIMARY KEY,
                content BLOB NOT NULL,
                FOREIGN KEY (version_id) REFERENCES versions(id)
            )",
            [],
        ).context("Failed to create version_contents table")?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_versions_config_id ON versions(config_id)",
            [],
        ).context("Failed to create versions index")?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_versions_created_at ON versions(created_at DESC)",
            [],
        ).context("Failed to create versions date index")?;

        Ok(())
    }

    pub fn insert_configuration(&self, config: &Configuration) -> Result<i64> {
        let created_at = config.created_at.to_rfc3339();
        let updated_at = config.updated_at.to_rfc3339();
        let file_path = config.file_path.to_string_lossy();

        self.conn.execute(
            "INSERT INTO configurations (name, file_path, description, created_at, updated_at) 
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![config.name, file_path, config.description, created_at, updated_at],
        ).context("Failed to insert configuration")?;

        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_all_configurations(&self) -> Result<Vec<Configuration>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, file_path, description, created_at, updated_at 
             FROM configurations ORDER BY updated_at DESC"
        ).context("Failed to prepare configurations query")?;

        let config_iter = stmt.query_map([], |row| {
            self.row_to_configuration(row)
        }).context("Failed to query configurations")?;

        let mut configurations = Vec::new();
        for config in config_iter {
            configurations.push(config?);
        }

        Ok(configurations)
    }

    pub fn get_configuration_by_id(&self, id: i64) -> Result<Option<Configuration>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, file_path, description, created_at, updated_at 
             FROM configurations WHERE id = ?1"
        ).context("Failed to prepare configuration query")?;

        let mut config_iter = stmt.query_map([id], |row| {
            self.row_to_configuration(row)
        }).context("Failed to query configuration")?;

        match config_iter.next() {
            Some(config) => Ok(Some(config?)),
            None => Ok(None),
        }
    }

    pub fn insert_version(&self, version: &Version) -> Result<i64> {
        let created_at = version.created_at.to_rfc3339();

        self.conn.execute(
            "INSERT INTO versions (config_id, version_name, content_hash, content_preview, file_size, created_at) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                version.config_id,
                version.version_name,
                version.content_hash,
                version.content_preview,
                version.file_size,
                created_at
            ],
        ).context("Failed to insert version")?;

        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_versions_by_config_id(&self, config_id: i64) -> Result<Vec<Version>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, config_id, version_name, content_hash, content_preview, file_size, created_at 
             FROM versions WHERE config_id = ?1 ORDER BY created_at DESC"
        ).context("Failed to prepare versions query")?;

        let version_iter = stmt.query_map([config_id], |row| {
            self.row_to_version(row)
        }).context("Failed to query versions")?;

        let mut versions = Vec::new();
        for version in version_iter {
            versions.push(version?);
        }

        Ok(versions)
    }

    pub fn insert_version_content(&self, version_content: &VersionContent) -> Result<()> {
        self.conn.execute(
            "INSERT INTO version_contents (version_id, content) VALUES (?1, ?2)",
            params![version_content.version_id, version_content.content],
        ).context("Failed to insert version content")?;

        Ok(())
    }

    pub fn get_version_content(&self, version_id: i64) -> Result<Option<VersionContent>> {
        let mut stmt = self.conn.prepare(
            "SELECT version_id, content FROM version_contents WHERE version_id = ?1"
        ).context("Failed to prepare version content query")?;

        let mut content_iter = stmt.query_map([version_id], |row| {
            Ok(VersionContent {
                version_id: row.get(0)?,
                content: row.get(1)?,
            })
        }).context("Failed to query version content")?;

        match content_iter.next() {
            Some(content) => Ok(Some(content?)),
            None => Ok(None),
        }
    }

    pub fn delete_configuration(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM configurations WHERE id = ?1", [id])
            .context("Failed to delete configuration")?;
        Ok(())
    }

    pub fn delete_version(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM versions WHERE id = ?1", [id])
            .context("Failed to delete version")?;
        Ok(())
    }

    fn row_to_configuration(&self, row: &Row) -> rusqlite::Result<Configuration> {
        let created_at_str: String = row.get(4)?;
        let updated_at_str: String = row.get(5)?;
        let file_path_str: String = row.get(2)?;

        let created_at = DateTime::parse_from_rfc3339(&created_at_str)
            .map_err(|_| rusqlite::Error::InvalidColumnType(4, "created_at".to_string(), rusqlite::types::Type::Text))?
            .with_timezone(&Utc);

        let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)
            .map_err(|_| rusqlite::Error::InvalidColumnType(5, "updated_at".to_string(), rusqlite::types::Type::Text))?
            .with_timezone(&Utc);

        Ok(Configuration {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            file_path: file_path_str.into(),
            description: row.get(3)?,
            created_at,
            updated_at,
        })
    }

    fn row_to_version(&self, row: &Row) -> rusqlite::Result<Version> {
        let created_at_str: String = row.get(6)?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)
            .map_err(|_| rusqlite::Error::InvalidColumnType(6, "created_at".to_string(), rusqlite::types::Type::Text))?
            .with_timezone(&Utc);

        Ok(Version {
            id: Some(row.get(0)?),
            config_id: row.get(1)?,
            version_name: row.get(2)?,
            content_hash: row.get(3)?,
            content_preview: row.get(4)?,
            file_size: row.get::<_, i64>(5)? as u64,
            created_at,
        })
    }
}