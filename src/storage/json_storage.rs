/// JSON存储管理器
/// 
/// 负责应用数据的本地JSON存储，包括：
/// - 主配置文件的读写 (config.json)
/// - 版本内容文件的管理 (versions/*.content)
/// - 备份文件的创建和清理 (backups/*.bak)
/// - 存储目录的初始化和维护

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

use crate::storage::models::AppConfig;

/// JSON存储管理器
/// 
/// 管理应用数据在文件系统中的存储，包括配置文件、版本内容、备份等
/// 
/// # 目录结构
/// ```text
/// ~/.multiconf/
/// ├── config.json           # 主配置文件
/// ├── versions/             # 版本内容目录
/// │   ├── uuid-1.content   # 版本内容文件
/// │   └── ...
/// ├── backups/             # 自动备份目录
/// │   ├── 20240115_103000_nginx.conf.bak
/// │   └── ...
/// └── logs/                # 操作日志 (未实现)
/// ```
pub struct JsonStorage {
    /// 配置根目录路径 (~/.multiconf/)
    config_dir: PathBuf,
    /// 主配置文件路径 (config.json)
    config_file: PathBuf,
    /// 版本内容存储目录 (versions/)
    versions_dir: PathBuf,
    /// 备份文件存储目录 (backups/)
    backups_dir: PathBuf,
}

impl JsonStorage {
    /// 创建新的JSON存储管理器实例
    /// 
    /// # 功能
    /// - 确定配置目录位置 (~/.multiconf/)
    /// - 自动创建必要的子目录
    /// - 初始化所有路径变量
    /// 
    /// # 返回值
    /// * `Result<Self>` - 成功返回存储管理器实例，失败返回错误
    /// 
    /// # 错误
    /// - 无法获取用户主目录
    /// - 无法创建必要的目录结构
    pub fn new() -> Result<Self> {
        // 获取配置根目录路径
        let config_dir = Self::get_config_directory()?;
        let config_file = config_dir.join("config.json");
        let versions_dir = config_dir.join("versions");
        let backups_dir = config_dir.join("backups");

        // 确保所有必要目录存在
        fs::create_dir_all(&config_dir)
            .context("无法创建配置根目录")?;
        fs::create_dir_all(&versions_dir)
            .context("无法创建版本目录")?;
        fs::create_dir_all(&backups_dir)
            .context("无法创建备份目录")?;

        Ok(Self {
            config_dir,
            config_file,
            versions_dir,
            backups_dir,
        })
    }

    /// 获取配置目录路径
    /// 
    /// 根据不同操作系统确定配置目录位置：
    /// - Windows: %USERPROFILE%/.multiconf
    /// - Unix-like: $HOME/.multiconf
    /// 
    /// # 返回值
    /// * `Result<PathBuf>` - 成功返回配置目录路径
    /// 
    /// # 错误
    /// - 无法获取用户主目录环境变量
    fn get_config_directory() -> Result<PathBuf> {
        #[cfg(target_os = "windows")]
        {
            // Windows系统使用USERPROFILE环境变量
            let home = std::env::var("USERPROFILE")
                .context("无法获取Windows用户配置目录")?;
            Ok(PathBuf::from(home).join(".multiconf"))
        }

        #[cfg(not(target_os = "windows"))]
        {
            // Unix-like系统使用HOME环境变量
            let home = std::env::var("HOME")
                .context("无法获取用户主目录")?;
            Ok(PathBuf::from(home).join(".multiconf"))
        }
    }

    /// 加载主配置文件
    /// 
    /// # 功能
    /// - 如果配置文件不存在，创建默认配置
    /// - 读取并解析JSON配置文件
    /// - 返回应用配置实例
    /// 
    /// # 返回值
    /// * `Result<AppConfig>` - 成功返回配置实例
    /// 
    /// # 错误
    /// - 文件读取失败
    /// - JSON解析失败
    pub fn load_config(&self) -> Result<AppConfig> {
        // 如果配置文件不存在，创建默认配置
        if !self.config_file.exists() {
            let config = AppConfig::new();
            self.save_config(&config)
                .context("无法创建默认配置文件")?;
            return Ok(config);
        }

        // 读取配置文件内容
        let json_content = fs::read_to_string(&self.config_file)
            .context("无法读取配置文件")?;
        
        // 解析JSON内容
        serde_json::from_str(&json_content)
            .context("配置文件格式错误，请检查JSON语法")
    }

    /// 保存主配置文件
    /// 
    /// # 参数
    /// * `config` - 要保存的配置实例
    /// 
    /// # 功能
    /// - 将配置序列化为格式化的JSON
    /// - 写入到配置文件，覆盖原有内容
    /// 
    /// # 返回值
    /// * `Result<()>` - 成功返回()，失败返回错误
    /// 
    /// # 错误
    /// - JSON序列化失败
    /// - 文件写入失败
    pub fn save_config(&self, config: &AppConfig) -> Result<()> {
        // 序列化为格式化的JSON，便于人类阅读
        let json_content = serde_json::to_string_pretty(config)
            .context("无法序列化配置数据")?;
        
        // 写入配置文件
        fs::write(&self.config_file, json_content)
            .context("无法写入配置文件")
    }

    /// 保存版本内容到文件
    /// 
    /// # 参数
    /// * `version_id` - 版本唯一标识符
    /// * `content` - 要保存的版本内容
    /// 
    /// # 功能
    /// - 将版本内容保存到 versions/{version_id}.content 文件
    /// - 使用二进制模式保存，支持任意文件格式
    /// 
    /// # 返回值
    /// * `Result<()>` - 成功返回()，失败返回错误
    pub fn save_version_content(&self, version_id: &str, content: &[u8]) -> Result<()> {
        let version_file = self.versions_dir.join(format!("{}.content", version_id));
        fs::write(version_file, content)
            .context("无法保存版本内容")
    }

    /// 加载版本内容从文件
    /// 
    /// # 参数
    /// * `version_id` - 版本唯一标识符
    /// 
    /// # 功能
    /// - 从 versions/{version_id}.content 文件读取内容
    /// - 以二进制方式读取，支持任意文件格式
    /// 
    /// # 返回值
    /// * `Result<Vec<u8>>` - 成功返回内容字节数组
    /// 
    /// # 错误
    /// - 版本文件不存在
    /// - 文件读取失败
    pub fn load_version_content(&self, version_id: &str) -> Result<Vec<u8>> {
        let version_file = self.versions_dir.join(format!("{}.content", version_id));
        fs::read(version_file)
            .context("无法读取版本内容，可能版本文件已损坏或删除")
    }

    /// 删除版本内容文件
    /// 
    /// # 参数
    /// * `version_id` - 版本唯一标识符
    /// 
    /// # 功能
    /// - 删除 versions/{version_id}.content 文件
    /// - 如果文件不存在，不报错
    /// 
    /// # 返回值
    /// * `Result<()>` - 成功返回()，失败返回错误
    pub fn delete_version_content(&self, version_id: &str) -> Result<()> {
        let version_file = self.versions_dir.join(format!("{}.content", version_id));
        // 只有文件存在时才删除，避免不必要的错误
        if version_file.exists() {
            fs::remove_file(version_file)
                .context("无法删除版本内容文件")?;
        }
        Ok(())
    }

    /// 创建文件备份
    /// 
    /// # 参数
    /// * `original_file` - 要备份的原始文件路径
    /// 
    /// # 功能
    /// - 在backups目录下创建带时间戳的备份文件
    /// - 备份文件名格式: YYYYMMDD_HHMMSS_原文件名.bak
    /// - 复制原文件内容到备份文件
    /// 
    /// # 返回值
    /// * `Result<PathBuf>` - 成功返回备份文件路径
    /// 
    /// # 错误
    /// - 原文件不存在
    /// - 无法创建备份文件
    /// - 文件复制失败
    pub fn create_backup(&self, original_file: &Path) -> Result<PathBuf> {
        // 生成时间戳
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        
        // 提取原文件名
        let file_name = original_file
            .file_name()
            .context("无效的文件路径")?
            .to_string_lossy();
        
        // 构造备份文件名
        let backup_name = format!("{}_{}.bak", timestamp, file_name);
        let backup_path = self.backups_dir.join(backup_name);
        
        // 复制原文件到备份路径
        fs::copy(original_file, &backup_path)
            .context("无法创建文件备份")?;
        
        Ok(backup_path)
    }

    /// 获取配置根目录路径
    /// 
    /// # 返回值
    /// * `&Path` - 配置根目录路径引用
    pub fn get_storage_directory(&self) -> &Path {
        &self.config_dir
    }

    /// 清理过期的备份文件
    /// 
    /// # 参数
    /// * `keep_days` - 保留的天数，超过此天数的备份将被删除
    /// 
    /// # 功能
    /// - 扫描backups目录下的所有文件
    /// - 根据文件创建时间判断是否过期
    /// - 删除超过保留期限的备份文件
    /// 
    /// # 返回值
    /// * `Result<()>` - 成功返回()，失败返回错误
    /// 
    /// # 注意
    /// - 此操作不可逆，请谨慎设置保留天数
    /// - 建议定期调用此方法避免备份文件过多
    pub fn cleanup_old_backups(&self, keep_days: u32) -> Result<()> {
        let now = chrono::Utc::now();
        let cutoff_time = now - chrono::Duration::days(keep_days as i64);

        // 遍历备份目录
        if let Ok(entries) = fs::read_dir(&self.backups_dir) {
            for entry in entries {
                if let Ok(entry) = entry {
                    // 获取文件元数据
                    if let Ok(metadata) = entry.metadata() {
                        // 检查文件创建时间
                        if let Ok(created) = metadata.created() {
                            let created_time = chrono::DateTime::<chrono::Utc>::from(created);
                            // 如果超过保留期限，删除文件
                            if created_time < cutoff_time {
                                let _ = fs::remove_file(entry.path()); // 忽略删除错误
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl Default for JsonStorage {
    /// 创建默认的JSON存储管理器
    /// 
    /// # Panics
    /// 如果无法初始化存储管理器将会panic，这通常表示系统环境有问题
    fn default() -> Self {
        Self::new().expect("无法初始化JSON存储系统")
    }
}