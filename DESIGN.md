# MultiConfManager 设计文档

## 项目概述

**项目名称**: MultiConfManager  
**项目描述**: 跨平台桌面配置文件多版本管理工具  
**目标平台**: Windows、macOS  
**设计理念**: 轻量级、简洁、高效、易同步  

### 核心功能

1. **配置管理**: 添加配置文件，自定义名称，保存文件绝对路径
2. **版本控制**: 基于文件内容创建版本快照，支持版本间切换
3. **文件操作**: 选择版本覆盖本地文件内容
4. **GUI界面**: 提供直观的图形用户界面
5. **云端同步**: JSON配置文件便于云端同步和备份

## 技术栈选择

### 推荐方案: **Iced + Rust**

```
前端UI:    Iced (Rust GUI框架)
后端逻辑:  Rust
数据存储:  JSON 配置文件
打包工具:  Cargo + 平台特定打包
```

### 技术栈对比分析

| 方案 | 打包大小 | 性能 | 开发效率 | 生态成熟度 | 推荐指数 |
|------|----------|------|----------|------------|----------|
| **Iced + Rust** | 3-8MB | 🟢 优秀 | 🟡 中等 | 🟡 发展中 | ⭐⭐⭐⭐⭐ |
| egui + Rust | 2-6MB | 🟢 优秀 | 🟡 中等 | 🟡 发展中 | ⭐⭐⭐⭐ |
| Avalonia + C# | 15-25MB | 🟢 良好 | 🟢 高效 | 🟢 成熟 | ⭐⭐⭐⭐ |
| Flutter + Rust | 50-100MB | 🟡 良好 | 🟢 高效 | 🟢 成熟 | ⭐⭐⭐ |

### Iced + JSON方案优势
- ✅ 超轻量级打包 (3-8MB，无数据库依赖)
- ✅ 原生性能，内存占用极低
- ✅ 声明式UI，代码结构清晰
- ✅ 纯Rust生态，零运行时依赖
- ✅ 跨平台原生支持
- ✅ JSON配置易于云端同步和版本控制
- ✅ 人类可读，便于调试和迁移

## 系统架构设计

### 整体架构

```
┌─────────────────────────────────────┐
│           UI Layer (Iced)           │
├─────────────────────────────────────┤
│          Business Layer             │
│ ┌─────────────┬─────────────────────┐ │
│ │ConfigManager│   VersionManager    │ │
│ ├─────────────┼─────────────────────┤ │
│ │FileManager  │   StorageManager    │ │
│ └─────────────┴─────────────────────┘ │
├─────────────────────────────────────┤
│          Storage Layer              │
│ ┌─────────────┬─────────────────────┐ │
│ │ JSON Config │    File System      │ │
│ └─────────────┴─────────────────────┘ │
└─────────────────────────────────────┘
```

### 模块职责

| 模块 | 职责 |
|------|------|
| **ConfigManager** | 配置CRUD操作，配置验证 |
| **VersionManager** | 版本创建、应用、删除，内容对比 |
| **FileManager** | 文件读写操作，路径验证，备份恢复 |
| **StorageManager** | JSON配置文件读写，数据序列化 |

## 数据模型设计

### JSON配置文件结构

**主配置文件**: `~/.multiconf/config.json`
```json
{
  "app_version": "0.1.0",
  "created_at": "2024-01-01T00:00:00Z",
  "updated_at": "2024-01-15T10:30:00Z",
  "configurations": [
    {
      "id": "uuid-1234-5678",
      "name": "nginx.conf",
      "file_path": "/etc/nginx/nginx.conf",
      "description": "Nginx主配置文件",
      "created_at": "2024-01-01T12:00:00Z",
      "updated_at": "2024-01-15T10:30:00Z",
      "versions": [
        {
          "id": "version-uuid-1",
          "version_name": "v1.0.0 (Initial)",
          "content_hash": "sha256:abc123...",
          "content_preview": "server {\n    listen 80;\n    ...",
          "file_size": 2048,
          "created_at": "2024-01-01T12:00:00Z"
        },
        {
          "id": "version-uuid-2", 
          "version_name": "v1.1.0 (SSL Config)",
          "content_hash": "sha256:def456...",
          "content_preview": "server {\n    listen 443 ssl;\n    ...",
          "file_size": 2304,
          "created_at": "2024-01-10T15:30:00Z"
        }
      ]
    }
  ],
  "settings": {
    "auto_backup": true,
    "preview_limit": 1024,
    "theme": "light"
  }
}
```

**版本内容存储**: `~/.multiconf/versions/{version-id}.content`
- 每个版本的完整内容单独存储为文件
- 文件名使用版本ID，便于管理和清理

### Rust数据结构

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub app_version: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub configurations: Vec<Configuration>,
    pub settings: AppSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Configuration {
    pub id: String,  // UUID
    pub name: String,
    pub file_path: PathBuf,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub versions: Vec<Version>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Version {
    pub id: String,  // UUID
    pub version_name: String,
    pub content_hash: String,
    pub content_preview: String,
    pub file_size: u64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub auto_backup: bool,
    pub preview_limit: usize,
    pub theme: String,
}
```

### 存储目录结构

```
~/.multiconf/
├── config.json           # 主配置文件
├── versions/             # 版本内容目录
│   ├── uuid-1.content   # 版本内容文件
│   ├── uuid-2.content
│   └── ...
├── backups/             # 自动备份目录
│   ├── 20240115_103000_nginx.conf.bak
│   └── ...
└── logs/                # 操作日志
    └── app.log
```

## 云端同步设计

### 同步策略

1. **配置文件同步**:
   - `config.json` 轻量级，适合实时同步
   - 包含所有元数据和版本信息
   - 支持冲突检测和合并

2. **版本内容同步**:
   - `versions/` 目录按需同步
   - 基于内容哈希去重
   - 增量同步，只传输新版本

3. **同步方案选择**:
   - **云盘同步**: 放置在Dropbox/OneDrive/iCloud同步目录
   - **Git仓库**: 利用Git进行版本控制和同步
   - **自定义云端**: 通过API同步到自建服务

### 冲突处理

```json
{
  "conflict_resolution": {
    "strategy": "merge",
    "last_sync": "2024-01-15T10:30:00Z",
    "conflicts": [
      {
        "config_id": "uuid-1234",
        "field": "versions",
        "local_version": 5,
        "remote_version": 6,
        "resolution": "merge_both"
      }
    ]
  }
}
```

## 用户界面设计

### 主界面

```
┌─────────────────────────────────────────────┐
│  MultiConfManager    ☁️ Synced    □  ▬  ✕   │
├─────────────────────────────────────────────┤
│  ➕ Add Config   🔄 Refresh   ☁️ Sync   ⚙️ │
├─────────────────────────────────────────────┤
│ Configuration List                          │
│ ┌─────────────────────────────────────────┐ │
│ │ 📄 nginx.conf           [📁] [🗑️] [⋯]   │ │
│ │    /etc/nginx/nginx.conf                │ │
│ │    3 versions • Modified 2h ago  ☁️     │ │
│ ├─────────────────────────────────────────┤ │
│ │ 📄 app.config           [📁] [🗑️] [⋯]   │ │
│ │    /app/config/app.config              │ │
│ │    5 versions • Modified 1d ago  ⏳     │ │
│ └─────────────────────────────────────────┘ │
│                                             │
│ Status: 2 configurations • 8 versions      │
└─────────────────────────────────────────────┘
```

### 同步状态指示
- ☁️ 已同步
- ⏳ 同步中
- ❌ 同步失败
- 📱 仅本地

### 交互流程

#### 1. 添加配置流程
```
主界面 → 点击"Add Config" → 文件选择器 
→ 输入配置名称/描述 → 确认 → 自动创建初始版本 
→ 自动同步到云端 → 返回主界面
```

#### 2. 云端同步流程
```
本地变更 → 自动/手动触发同步 → 上传config.json
→ 检查版本内容差异 → 上传新版本文件
→ 更新同步状态 → 通知用户完成
```

## 实现计划

### 阶段1: 基础JSON存储 (Week 1-2)
- [x] 项目初始化，Iced环境搭建
- [ ] JSON配置文件读写模块
- [ ] 配置管理模块 (CRUD)
- [ ] 基础UI界面 (主界面、配置列表)

### 阶段2: 版本管理 (Week 3-4) 
- [ ] 版本创建和JSON存储
- [ ] 文件内容读取和版本生成
- [ ] 版本应用功能 (覆盖文件)
- [ ] 配置详情界面

### 阶段3: 云端同步 (Week 5-6)
- [ ] 云盘目录监控和同步
- [ ] 冲突检测和解决机制
- [ ] 同步状态界面
- [ ] 设置界面和同步配置

### 阶段4: 优化发布 (Week 7)
- [ ] 界面美化和用户体验优化
- [ ] 错误处理和用户反馈
- [ ] Windows/macOS打包配置
- [ ] 测试和文档完善

## 项目结构

```
multi-conf-manager/
├── src/
│   ├── main.rs                 # 应用入口
│   ├── ui/
│   │   ├── app.rs              # Iced应用主逻辑
│   │   ├── main_view.rs        # 主界面
│   │   ├── config_detail.rs    # 配置详情界面
│   │   ├── sync_view.rs        # 同步状态界面
│   │   └── components/         # UI组件
│   ├── core/
│   │   ├── config_manager.rs   # 配置管理
│   │   ├── version_manager.rs  # 版本管理
│   │   ├── file_manager.rs     # 文件操作
│   │   └── sync_manager.rs     # 同步管理
│   ├── storage/
│   │   ├── json_storage.rs     # JSON存储
│   │   ├── models.rs           # 数据模型
│   │   └── migration.rs        # 数据迁移
│   └── utils/
│       ├── helpers.rs          # 工具函数
│       └── crypto.rs           # 哈希和加密
├── assets/                     # 资源文件
├── Cargo.toml                  # 项目配置
├── README.md                   # 项目说明
├── DESIGN.md                   # 设计文档
└── CLAUDE.md                   # AI开发约束
```

## 关键技术特性

### 安全特性
- 文件操作前自动备份
- 原子性版本应用 (失败时自动回滚)
- 文件路径验证和权限检查
- 内容完整性校验 (SHA-256)
- 敏感信息本地存储，不上传云端

### 性能优化
- 大文件内容预览限制 (前1KB)
- JSON增量序列化
- 异步文件操作
- UI响应性保证
- 版本内容按需加载

### 用户体验
- 拖拽添加配置文件
- 版本内容diff对比 (可选实现)
- 快捷键支持
- 深色/浅色主题
- 实时同步状态提示
- 离线模式支持

## 优势总结

### 相比数据库方案的优势

| 特性 | JSON方案 | SQLite方案 |
|------|----------|------------|
| **打包大小** | 3-8MB | 5-15MB |
| **启动速度** | 极快 | 快 |
| **云端同步** | 原生支持 | 需要额外开发 |
| **数据可读性** | 人类可读 | 二进制 |
| **迁移便利性** | 复制文件即可 | 需要导出/导入 |
| **版本控制** | Git友好 | 不友好 |
| **调试便利性** | 直接查看JSON | 需要工具 |
| **跨平台兼容** | 100%兼容 | 99%兼容 |

### 云端同步优势
- 📱 多设备同步：配置在所有设备间保持一致
- 📦 数据备份：云端自动备份，防止数据丢失
- 🔄 版本历史：云端保留完整版本历史
- 👥 团队协作：可分享配置给团队成员
- 🚀 快速部署：新环境快速恢复配置

## 结论

重构后的设计采用 **Iced + Rust + JSON** 技术栈，相比数据库方案：
- 打包体积减少40%以上
- 原生支持云端同步
- 数据格式人类可读
- 迁移和备份更简单

预计开发周期：**7周**  
预计打包大小：**3-8MB**  
目标用户体验：**简洁、快速、可靠、同步无缝**