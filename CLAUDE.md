# Claude Code 开发约束文档

## 禁用命令规范

### 构建命令约束
- ❌ 禁止使用 `cargo build`
- ❌ 禁止使用 `cargo run` 
- ❌ 禁止使用 `cargo clean`
- ❌ 禁止使用 `cargo test`

### 数据库命令约束
- ❌ 禁止使用 `mysql` 命令
- ❌ 禁止使用 `psql` 命令
- ❌ 禁止直接操作数据库命令行工具

### 测试代码约束
- ❌ 禁止生成测试代码
- ❌ 禁止生成测试脚本
- ❌ 禁止生成任何测试相关文件

## 代码注释和文档规范

### 强制注释要求
- ✅ **所有公共函数**必须添加中文文档注释
- ✅ **所有结构体和枚举**必须添加中文文档注释
- ✅ **复杂业务逻辑**必须添加行内中文注释
- ✅ **关键算法步骤**必须添加详细说明

### 文档注释格式
```rust
/// 配置文件管理器
/// 
/// 负责配置文件的增删改查操作，使用JSON格式存储
/// 支持自动保存和配置验证功能
pub struct ConfigManager {
    // 字段注释
}

/// 添加新的配置文件
/// 
/// # 参数
/// * `name` - 配置文件名称
/// * `file_path` - 配置文件绝对路径
/// * `description` - 可选的配置描述
/// 
/// # 返回值
/// * `Result<String>` - 成功返回配置ID，失败返回错误信息
/// 
/// # 示例
/// ```rust
/// let config_id = manager.add_configuration(
///     "nginx.conf".to_string(),
///     PathBuf::from("/etc/nginx/nginx.conf"),
///     Some("Nginx主配置文件".to_string())
/// )?;
/// ```
pub fn add_configuration(&mut self, name: String, file_path: PathBuf, description: Option<String>) -> Result<String> {
    // 验证文件路径是否有效
    if !validate_file_path(&file_path) {
        return Err(anyhow::anyhow!("文件路径无效: {:?}", file_path));
    }
    
    // 创建新配置实例
    let config = Configuration::new(name, file_path, description);
    // ...
}
```

### 行内注释规范
```rust
pub fn process_file(&self, file_path: &Path) -> Result<()> {
    // 1. 读取文件内容
    let content = fs::read(file_path)?;
    
    // 2. 计算文件哈希值用于版本去重
    let hash = calculate_hash(&content);
    
    // 3. 检查是否已存在相同版本
    if self.version_exists(&hash) {
        return Ok(()); // 跳过重复版本
    }
    
    // 4. 创建新版本记录
    let version = self.create_version(content, hash)?;
    
    // 5. 保存到存储系统
    self.save_version(version)?;
    
    Ok(())
}
```

### 注释内容要求
1. **功能说明**: 清楚描述函数或模块的作用
2. **参数说明**: 详细说明每个参数的含义和类型
3. **返回值说明**: 说明返回值的含义和可能的状态
4. **错误处理**: 说明可能的错误情况和处理方式
5. **使用示例**: 提供简单的使用示例代码
6. **注意事项**: 标注重要的使用注意事项

### 特殊注释标记
- `// TODO:` - 待完成的功能
- `// FIXME:` - 需要修复的问题
- `// HACK:` - 临时解决方案
- `// NOTE:` - 重要说明
- `// SAFETY:` - 不安全代码的安全说明

## Git提交规范

### 提交类型分类
- `feat`: 新功能开发
- `fix`: Bug修复
- `docs`: 文档更新
- `style`: 代码格式调整（不影响功能）
- `refactor`: 代码重构（不新增功能，不修复bug）
- `perf`: 性能优化
- `test`: 测试相关
- `chore`: 构建过程或辅助工具的变动

### 提交流程
1. 分析当前改动代码，确定提交类型
2. 列出要提交的文件清单
3. 编写清晰的提交信息，格式：`类型: 简要描述`
4. **重要**: 必须与用户确认提交文件和提交信息后再执行commit
5. 排除敏感文件（如.env文件）
6. 提交信息使用中文，简洁明了

### 提交信息示例
```
feat: 添加用户注册邮箱验证功能
fix: 修复密码重置token过期判断错误
docs: 更新API接口文档
refactor: 重构邮件服务使用模板引擎
style: 统一前端密码强度指示器样式
```

### 通用提交检查清单
- [ ] 分析提交类型并编写规范的commit message
- [ ] 与用户确认提交文件清单和提交信息
- [ ] 排除敏感配置文件后提交
- [ ] 确保所有新增代码都有中文注释
- [ ] 验证代码符合项目规范

## 开发注意事项
1. 所有代码修改都应该遵循项目的编码规范
2. 重要功能实现前需要与用户确认设计方案
3. 避免生成可能包含安全风险的代码
4. 保持代码简洁和可维护性
5. **所有新增代码必须包含完整的中文注释**
6. **函数复杂度超过10行必须添加行内注释**