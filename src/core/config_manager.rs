/// 配置文件管理器
/// 
/// 负责配置文件的增删改查操作，是应用的核心业务逻辑之一
/// 
/// # 主要功能
/// - 添加新的配置文件到管理列表
/// - 删除不需要的配置文件
/// - 查询和更新配置信息
/// - 与JSON存储系统交互，实现数据持久化
/// 
/// # 设计原则
/// - 内存中维护配置状态，提高读取性能
/// - 每次修改后自动保存到磁盘，确保数据一致性
/// - 提供简洁的API接口，隐藏存储实现细节

use anyhow::{Context, Result};
use std::path::PathBuf;

use crate::storage::json_storage::JsonStorage;
use crate::storage::models::{AppConfig, Configuration};
use crate::utils::helpers::validate_file_path;

/// 配置文件管理器
/// 
/// 管理应用中所有的配置文件，包括其元数据和版本历史
/// 使用JSON存储系统持久化数据，内存中缓存配置状态
pub struct ConfigManager {
    /// JSON存储管理器，负责数据持久化
    storage: JsonStorage,
    /// 应用配置实例，内存中的配置数据缓存
    app_config: AppConfig,
}

impl ConfigManager {
    /// 创建新的配置管理器实例
    /// 
    /// # 功能
    /// - 初始化JSON存储系统
    /// - 从磁盘加载现有配置数据
    /// - 如果配置文件不存在，创建默认配置
    /// 
    /// # 返回值
    /// * `Result<Self>` - 成功返回管理器实例，失败返回错误信息
    /// 
    /// # 错误情况
    /// - 无法初始化存储系统 (权限问题、磁盘空间不足等)
    /// - 配置文件损坏无法解析
    /// - 系统环境问题 (无法获取用户目录等)
    /// 
    /// # 示例
    /// ```rust
    /// let mut manager = ConfigManager::new()?;
    /// ```
    pub fn new() -> Result<Self> {
        // 初始化JSON存储系统
        let storage = JsonStorage::new()
            .context("无法初始化存储系统，请检查磁盘空间和权限")?;
        
        // 从磁盘加载配置数据
        let app_config = storage.load_config()
            .context("无法加载配置数据，可能配置文件已损坏")?;
        
        Ok(Self {
            storage,
            app_config,
        })
    }

    /// 添加新的配置文件到管理列表
    /// 
    /// # 参数
    /// * `name` - 配置文件的显示名称，用户可自定义
    /// * `file_path` - 配置文件的绝对路径
    /// * `description` - 可选的配置描述信息
    /// 
    /// # 返回值
    /// * `Result<String>` - 成功返回配置的唯一ID，失败返回错误信息
    /// 
    /// # 功能流程
    /// 1. 验证文件路径的有效性
    /// 2. 创建新的配置实例 (自动生成UUID)
    /// 3. 添加到内存中的配置列表
    /// 4. 保存配置到磁盘
    /// 
    /// # 错误情况
    /// - 文件路径无效 (文件不存在、权限不足等)
    /// - 配置保存失败 (磁盘空间不足、权限问题等)
    /// 
    /// # 示例
    /// ```rust
    /// let config_id = manager.add_configuration(
    ///     "Nginx配置".to_string(),
    ///     PathBuf::from("/etc/nginx/nginx.conf"),
    ///     Some("Web服务器主配置文件".to_string())
    /// )?;
    /// println!("配置添加成功，ID: {}", config_id);
    /// ```
    pub fn add_configuration(
        &mut self,
        name: String,
        file_path: PathBuf,
        description: Option<String>,
    ) -> Result<String> {
        // 验证文件路径是否有效
        if !validate_file_path(&file_path) {
            return Err(anyhow::anyhow!("文件路径无效: {:?}，请确保文件存在且可访问", file_path));
        }

        // 创建新的配置实例，自动生成UUID和时间戳
        let config = Configuration::new(name, file_path, description);
        let config_id = config.id.clone(); // 保存ID用于返回
        
        // 添加到内存中的配置列表
        self.app_config.add_configuration(config);
        
        // 保存配置到磁盘，确保数据持久化
        self.save_config()
            .context("配置添加失败，无法保存到磁盘")?;
        
        Ok(config_id)
    }

    /// 获取所有配置文件的只读引用
    /// 
    /// # 返回值
    /// * `&Vec<Configuration>` - 配置文件列表的只读引用
    /// 
    /// # 用途
    /// - UI界面显示配置列表
    /// - 统计配置数量
    /// - 遍历所有配置进行批量操作
    /// 
    /// # 示例
    /// ```rust
    /// let configurations = manager.get_all_configurations();
    /// println!("共有 {} 个配置文件", configurations.len());
    /// for config in configurations {
    ///     println!("配置: {}, 路径: {:?}", config.name, config.file_path);
    /// }
    /// ```
    pub fn get_all_configurations(&self) -> &Vec<Configuration> {
        &self.app_config.configurations
    }

    /// 根据ID获取指定配置的只读引用
    /// 
    /// # 参数
    /// * `id` - 配置的唯一标识符
    /// 
    /// # 返回值
    /// * `Option<&Configuration>` - 找到返回配置引用，未找到返回None
    /// 
    /// # 用途
    /// - 查看配置详细信息
    /// - 检查配置是否存在
    /// - 获取配置的版本列表
    /// 
    /// # 示例
    /// ```rust
    /// if let Some(config) = manager.get_configuration(&config_id) {
    ///     println!("配置名称: {}", config.name);
    ///     println!("版本数量: {}", config.versions.len());
    /// } else {
    ///     println!("配置不存在");
    /// }
    /// ```
    pub fn get_configuration(&self, id: &str) -> Option<&Configuration> {
        self.app_config.get_configuration(id)
    }

    /// 根据ID获取指定配置的可变引用
    /// 
    /// # 参数
    /// * `id` - 配置的唯一标识符
    /// 
    /// # 返回值
    /// * `Option<&mut Configuration>` - 找到返回可变引用，未找到返回None
    /// 
    /// # 用途
    /// - 修改配置信息 (名称、描述等)
    /// - 添加或删除版本
    /// - 更新配置时间戳
    /// 
    /// # 注意
    /// 修改配置后需要调用 `save_config()` 保存到磁盘
    /// 
    /// # 示例
    /// ```rust
    /// if let Some(config) = manager.get_configuration_mut(&config_id) {
    ///     config.description = Some("更新的描述".to_string());
    ///     manager.save_config()?; // 保存修改
    /// }
    /// ```
    pub fn get_configuration_mut(&mut self, id: &str) -> Option<&mut Configuration> {
        self.app_config.get_configuration_mut(id)
    }

    /// 删除指定ID的配置文件
    /// 
    /// # 参数
    /// * `id` - 要删除的配置ID
    /// 
    /// # 返回值
    /// * `Result<()>` - 成功返回()，失败返回错误信息
    /// 
    /// # 功能流程
    /// 1. 查找要删除的配置
    /// 2. 删除所有关联的版本内容文件
    /// 3. 从配置列表中移除配置
    /// 4. 保存更新后的配置到磁盘
    /// 
    /// # 注意
    /// - 此操作不可逆，会永久删除配置和所有版本数据
    /// - 删除前建议用户确认
    /// 
    /// # 示例
    /// ```rust
    /// manager.delete_configuration(&config_id)?;
    /// println!("配置删除成功");
    /// ```
    pub fn delete_configuration(&mut self, id: &str) -> Result<()> {
        // 获取要删除的配置，用于清理版本文件
        if let Some(config) = self.app_config.get_configuration(id) {
            // 删除所有关联的版本内容文件
            for version in &config.versions {
                // 忽略版本文件删除错误，继续删除其他版本
                let _ = self.storage.delete_version_content(&version.id);
            }
        }
        
        // 从配置列表中移除配置
        self.app_config.remove_configuration(id);
        
        // 保存更新后的配置
        self.save_config()
            .context("配置删除失败，无法保存更新")
    }

    /// 更新指定配置的最后修改时间戳
    /// 
    /// # 参数
    /// * `id` - 配置ID
    /// 
    /// # 返回值
    /// * `Result<()>` - 成功返回()，失败返回错误
    /// 
    /// # 用途
    /// - 配置内容发生变化时更新时间戳
    /// - 版本操作后标记配置已修改
    /// - UI界面显示最后修改时间
    /// 
    /// # 示例
    /// ```rust
    /// manager.update_configuration_timestamp(&config_id)?;
    /// ```
    pub fn update_configuration_timestamp(&mut self, id: &str) -> Result<()> {
        // 查找配置并更新时间戳
        if let Some(config) = self.app_config.get_configuration_mut(id) {
            config.updated_at = chrono::Utc::now();
            // 保存到磁盘确保时间戳持久化
            self.save_config()?;
        }
        Ok(())
    }

    /// 保存配置数据到磁盘
    /// 
    /// # 返回值
    /// * `Result<()>` - 成功返回()，失败返回错误
    /// 
    /// # 功能
    /// - 将内存中的配置数据序列化为JSON
    /// - 写入到磁盘文件中
    /// - 确保数据持久化
    /// 
    /// # 错误情况
    /// - 磁盘空间不足
    /// - 权限不足
    /// - JSON序列化失败
    fn save_config(&self) -> Result<()> {
        self.storage.save_config(&self.app_config)
            .context("无法保存配置文件，请检查磁盘空间和权限")
    }

    /// 从磁盘重新加载配置数据
    /// 
    /// # 返回值
    /// * `Result<()>` - 成功返回()，失败返回错误
    /// 
    /// # 用途
    /// - 刷新配置数据
    /// - 恢复到磁盘保存的状态
    /// - 同步多个实例间的数据变更
    /// 
    /// # 注意
    /// 此操作会丢失未保存的内存修改
    /// 
    /// # 示例
    /// ```rust
    /// manager.reload_config()?;
    /// println!("配置已重新加载");
    /// ```
    pub fn reload_config(&mut self) -> Result<()> {
        self.app_config = self.storage.load_config()
            .context("无法重新加载配置，可能配置文件已损坏")?;
        Ok(())
    }
}