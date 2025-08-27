/// 数据模型定义
/// 
/// 定义了应用程序的核心数据结构，包括：
/// - 应用配置 (AppConfig)
/// - 配置文件信息 (Configuration) 
/// - 版本信息 (Version)
/// - 应用设置 (AppSettings)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

/// 应用主配置结构
/// 
/// 包含应用的所有配置数据，作为JSON文件的根结构
/// 存储在 ~/.multiconf/config.json 文件中
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// 应用版本号，用于数据迁移兼容性检查
    pub app_version: String,
    /// 配置创建时间
    pub created_at: DateTime<Utc>,
    /// 最后更新时间，每次保存时自动更新
    pub updated_at: DateTime<Utc>,
    /// 所有配置文件列表
    pub configurations: Vec<Configuration>,
    /// 应用设置选项
    pub settings: AppSettings,
}

impl AppConfig {
    /// 创建新的应用配置实例
    /// 
    /// # 返回值
    /// * `Self` - 包含默认设置的新配置实例
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            app_version: "0.1.0".to_string(),
            created_at: now,
            updated_at: now,
            configurations: Vec::new(),
            settings: AppSettings::default(),
        }
    }

    /// 添加新配置到配置列表
    /// 
    /// # 参数
    /// * `config` - 要添加的配置实例
    /// 
    /// # 功能
    /// - 将配置添加到内部列表
    /// - 自动更新最后修改时间
    pub fn add_configuration(&mut self, config: Configuration) {
        self.configurations.push(config);
        self.updated_at = Utc::now(); // 更新时间戳
    }

    /// 从配置列表中移除指定配置
    /// 
    /// # 参数
    /// * `config_id` - 要移除的配置ID
    /// 
    /// # 功能
    /// - 根据ID过滤移除配置
    /// - 自动更新最后修改时间
    pub fn remove_configuration(&mut self, config_id: &str) {
        // 使用retain过滤保留不匹配的配置
        self.configurations.retain(|c| c.id != config_id);
        self.updated_at = Utc::now(); // 更新时间戳
    }

    /// 获取指定ID的可变配置引用
    /// 
    /// # 参数
    /// * `config_id` - 配置ID
    /// 
    /// # 返回值
    /// * `Option<&mut Configuration>` - 找到则返回可变引用，否则返回None
    pub fn get_configuration_mut(&mut self, config_id: &str) -> Option<&mut Configuration> {
        self.configurations.iter_mut().find(|c| c.id == config_id)
    }

    /// 获取指定ID的配置只读引用
    /// 
    /// # 参数
    /// * `config_id` - 配置ID
    /// 
    /// # 返回值
    /// * `Option<&Configuration>` - 找到则返回只读引用，否则返回None
    pub fn get_configuration(&self, config_id: &str) -> Option<&Configuration> {
        self.configurations.iter().find(|c| c.id == config_id)
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// 配置文件信息结构
/// 
/// 存储单个配置文件的元数据和版本历史
/// 每个配置对应一个实际的系统文件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Configuration {
    /// 唯一标识符，使用UUID生成
    pub id: String,
    /// 配置显示名称，用户可自定义
    pub name: String,
    /// 配置文件的绝对路径
    pub file_path: PathBuf,
    /// 可选的配置描述信息
    pub description: Option<String>,
    /// 配置创建时间
    pub created_at: DateTime<Utc>,
    /// 最后更新时间
    pub updated_at: DateTime<Utc>,
    /// 该配置的所有版本列表
    pub versions: Vec<Version>,
}

impl Configuration {
    /// 创建新的配置实例
    /// 
    /// # 参数
    /// * `name` - 配置显示名称
    /// * `file_path` - 配置文件路径
    /// * `description` - 可选描述
    /// 
    /// # 返回值
    /// * `Self` - 新配置实例，自动生成UUID和时间戳
    pub fn new(name: String, file_path: PathBuf, description: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(), // 生成唯一ID
            name,
            file_path,
            description,
            created_at: now,
            updated_at: now,
            versions: Vec::new(), // 初始化空版本列表
        }
    }

    /// 添加新版本到版本历史
    /// 
    /// # 参数
    /// * `version` - 要添加的版本实例
    /// 
    /// # 功能
    /// - 将版本添加到历史列表
    /// - 更新配置的最后修改时间
    pub fn add_version(&mut self, version: Version) {
        self.versions.push(version);
        self.updated_at = Utc::now(); // 更新时间戳
    }

    /// 移除指定版本
    /// 
    /// # 参数
    /// * `version_id` - 要移除的版本ID
    /// 
    /// # 功能
    /// - 从版本列表中移除指定版本
    /// - 更新配置的最后修改时间
    pub fn remove_version(&mut self, version_id: &str) {
        // 使用retain过滤保留不匹配的版本
        self.versions.retain(|v| v.id != version_id);
        self.updated_at = Utc::now(); // 更新时间戳
    }

    /// 获取指定ID的版本
    /// 
    /// # 参数
    /// * `version_id` - 版本ID
    /// 
    /// # 返回值
    /// * `Option<&Version>` - 找到则返回版本引用，否则返回None
    pub fn get_version(&self, version_id: &str) -> Option<&Version> {
        self.versions.iter().find(|v| v.id == version_id)
    }

    /// 获取最新创建的版本
    /// 
    /// # 返回值
    /// * `Option<&Version>` - 最新版本引用，如果没有版本则返回None
    /// 
    /// # 算法
    /// 通过比较创建时间找出最新的版本
    pub fn get_latest_version(&self) -> Option<&Version> {
        self.versions
            .iter()
            .max_by(|a, b| a.created_at.cmp(&b.created_at)) // 按创建时间排序取最大值
    }
}

/// 版本信息结构
/// 
/// 存储配置文件的某个特定版本的元数据
/// 实际内容存储在单独的文件中，通过ID关联
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Version {
    /// 版本唯一标识符，使用UUID生成
    pub id: String,
    /// 版本显示名称，如"v1.0.0 (Initial)"
    pub version_name: String,
    /// 内容SHA-256哈希值，用于去重和完整性校验
    pub content_hash: String,
    /// 内容预览，通常为前1KB内容
    pub content_preview: String,
    /// 文件大小，单位字节
    pub file_size: u64,
    /// 版本创建时间
    pub created_at: DateTime<Utc>,
}

impl Version {
    /// 创建新版本实例
    /// 
    /// # 参数
    /// * `version_name` - 版本显示名称
    /// * `content_hash` - 内容哈希值
    /// * `content_preview` - 内容预览文本
    /// * `file_size` - 文件大小
    /// 
    /// # 返回值
    /// * `Self` - 新版本实例，自动生成UUID和时间戳
    pub fn new(
        version_name: String,
        content_hash: String,
        content_preview: String,
        file_size: u64,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(), // 生成唯一ID
            version_name,
            content_hash,
            content_preview,
            file_size,
            created_at: Utc::now(), // 记录创建时间
        }
    }
}

/// 应用设置结构
/// 
/// 存储用户的偏好设置和应用配置选项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// 是否自动备份原文件，默认true
    pub auto_backup: bool,
    /// 内容预览的字符限制，默认1024字符
    pub preview_limit: usize,
    /// 界面主题，支持"light"和"dark"
    pub theme: String,
}

impl Default for AppSettings {
    /// 创建默认应用设置
    /// 
    /// # 默认值
    /// - auto_backup: true (启用自动备份)
    /// - preview_limit: 1024 (预览1KB内容)
    /// - theme: "light" (浅色主题)
    fn default() -> Self {
        Self {
            auto_backup: true,
            preview_limit: 1024,
            theme: "light".to_string(),
        }
    }
}