use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

pub fn calculate_file_hash<P: AsRef<Path>>(file_path: P) -> Result<String, std::io::Error> {
    let content = fs::read(file_path)?;
    let mut hasher = Sha256::new();
    hasher.update(&content);
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn read_file_with_preview<P: AsRef<Path>>(file_path: P, preview_limit: usize) -> Result<(Vec<u8>, String), std::io::Error> {
    let content = fs::read(file_path)?;
    let preview = if content.len() > preview_limit {
        String::from_utf8_lossy(&content[..preview_limit]).to_string() + "..."
    } else {
        String::from_utf8_lossy(&content).to_string()
    };
    Ok((content, preview))
}

pub fn format_file_size(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = size as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{} {}", size as u64, UNITS[unit_index])
    } else {
        format!("{:.1} {}", size, UNITS[unit_index])
    }
}

pub fn validate_file_path<P: AsRef<Path>>(file_path: P) -> bool {
    let path = file_path.as_ref();
    path.exists() && path.is_file()
}