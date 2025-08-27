# MultiConfManager 设计文档

## 项目概述

**项目名称**: MultiConfManager  
**项目描述**: 跨平台桌面配置文件多版本管理工具  
**目标平台**: Windows、macOS  
**设计理念**: 轻量级、简洁、高效  

### 核心功能

1. **配置管理**: 添加配置文件，自定义名称，保存文件绝对路径
2. **版本控制**: 基于文件内容创建版本快照，支持版本间切换
3. **文件操作**: 选择版本覆盖本地文件内容
4. **GUI界面**: 提供直观的图形用户界面

## 技术栈选择

### 推荐方案: **Iced + Rust**

```
前端UI:  Iced (Rust GUI框架)
后端逻辑: Rust
数据存储: SQLite
打包工具: Cargo + 平台特定打包
```

### 技术栈对比分析

| 方案 | 打包大小 | 性能 | 开发效率 | 生态成熟度 | 推荐指数 |
|------|----------|------|----------|------------|----------|
| **Iced + Rust** | 5-15MB | 🟢 优秀 | 🟡 中等 | 🟡 发展中 | ⭐⭐⭐⭐⭐ |
| egui + Rust | 2-8MB | 🟢 优秀 | 🟡 中等 | 🟡 发展中 | ⭐⭐⭐⭐ |
| Avalonia + C# | 15-25MB | 🟢 良好 | 🟢 高效 | 🟢 成熟 | ⭐⭐⭐⭐ |
| Flutter + Rust | 50-100MB | 🟡 良好 | 🟢 高效 | 🟢 成熟 | ⭐⭐⭐ |

### Iced选择理由
- ✅ 轻量级打包 (5-15MB)
- ✅ 原生性能，内存占用低
- ✅ 声明式UI，代码结构清晰
- ✅ 纯Rust生态，无额外运行时
- ✅ 跨平台原生支持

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
│ │FileManager  │   NotificationMgr   │ │
│ └─────────────┴─────────────────────┘ │
├─────────────────────────────────────┤
│          Data Layer                 │
│ ┌─────────────┬─────────────────────┐ │
│ │  SQLite DB  │    File System      │ │
│ └─────────────┴─────────────────────┘ │
└─────────────────────────────────────┘
```

### 模块职责

| 模块 | 职责 |
|------|------|
| **ConfigManager** | 配置CRUD操作，配置验证 |
| **VersionManager** | 版本创建、应用、删除，内容对比 |
| **FileManager** | 文件读写操作，路径验证，备份恢复 |
| **NotificationMgr** | 用户通知，错误处理，状态反馈 |
| **DatabaseManager** | 数据持久化，事务管理 |

## 数据模型设计

### 数据库设计 (SQLite)

```sql
-- 配置表
CREATE TABLE configurations (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    file_path TEXT NOT NULL UNIQUE,
    description TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- 版本表
CREATE TABLE versions (
    id INTEGER PRIMARY KEY,
    config_id INTEGER NOT NULL,
    version_name TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    content_preview TEXT,
    file_size INTEGER,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (config_id) REFERENCES configurations(id)
);

-- 版本内容表 (存储完整内容)
CREATE TABLE version_contents (
    version_id INTEGER PRIMARY KEY,
    content BLOB NOT NULL,
    FOREIGN KEY (version_id) REFERENCES versions(id)
);

-- 索引优化
CREATE INDEX idx_versions_config_id ON versions(config_id);
CREATE INDEX idx_versions_created_at ON versions(created_at DESC);
```

### Rust数据结构

```rust
#[derive(Debug, Clone)]
pub struct Configuration {
    pub id: Option<i64>,
    pub name: String,
    pub file_path: PathBuf,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Version {
    pub id: Option<i64>,
    pub config_id: i64,
    pub version_name: String,
    pub content_hash: String,
    pub content_preview: String,
    pub file_size: u64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug)]
pub struct VersionContent {
    pub version_id: i64,
    pub content: Vec<u8>,
}
```

## 用户界面设计

### 主界面

```
┌─────────────────────────────────────────────┐
│  MultiConfManager        □  ▬  ✕           │
├─────────────────────────────────────────────┤
│  ➕ Add Config     🔄 Refresh    ⚙️ Settings │
├─────────────────────────────────────────────┤
│ Configuration List                          │
│ ┌─────────────────────────────────────────┐ │
│ │ 📄 nginx.conf           [📁] [🗑️] [⋯]   │ │
│ │    /etc/nginx/nginx.conf                │ │
│ │    3 versions • Modified 2h ago         │ │
│ ├─────────────────────────────────────────┤ │
│ │ 📄 app.config           [📁] [🗑️] [⋯]   │ │
│ │    /app/config/app.config              │ │
│ │    5 versions • Modified 1d ago         │ │
│ └─────────────────────────────────────────┘ │
│                                             │
│ Status: 2 configurations managed           │
└─────────────────────────────────────────────┘
```

### 配置详情界面

```
┌─────────────────────────────────────────────┐
│  ← Back    nginx.conf Configuration         │
├─────────────────────────────────────────────┤
│ Path: /etc/nginx/nginx.conf                 │
│ Last Modified: 2024-01-15 10:30:00         │
├─────────────────────────────────────────────┤
│  ➕ New Version    🔄 Sync Current File     │
├─────────────────────────────────────────────┤
│ Versions                                    │
│ ┌─────────────────────────────────────────┐ │
│ │ 📋 v1.0.0 (Initial)                    │ │
│ │    2024-01-01 12:00  •  2.1KB  [⚡][✏️] │ │
│ ├─────────────────────────────────────────┤ │
│ │ 📋 v1.1.0 (SSL Config)                 │ │
│ │    2024-01-10 15:30  •  2.3KB  [⚡][✏️] │ │
│ ├─────────────────────────────────────────┤ │
│ │ 📋 Current File State                   │ │
│ │    Now              •  2.4KB  [💾]     │ │
│ └─────────────────────────────────────────┘ │
│                                             │
│ [⚡ Apply] [✏️ Rename] [🗑️ Delete] [💾 Save] │
└─────────────────────────────────────────────┘
```

### 交互流程

#### 1. 添加配置流程
```
主界面 → 点击"Add Config" → 文件选择器 
→ 输入配置名称/描述 → 确认 → 自动创建初始版本 
→ 返回主界面
```

#### 2. 版本管理流程
```
主界面 → 点击配置项 → 配置详情页面
├── 创建版本: 读取当前文件 → 输入版本名 → 保存
├── 应用版本: 选择版本 → 确认覆盖 → 写入文件
├── 重命名版本: 选择版本 → 输入新名称 → 确认
└── 删除版本: 选择版本 → 确认删除
```

## 实现计划

### 阶段1: 核心功能 (Week 1-2)
- [ ] 项目初始化，Iced环境搭建
- [ ] SQLite数据库设计和初始化
- [ ] 配置管理模块 (CRUD)
- [ ] 基础UI界面 (主界面、配置列表)

### 阶段2: 版本管理 (Week 3-4)
- [ ] 版本创建和存储
- [ ] 文件内容读取和版本生成
- [ ] 版本应用功能 (覆盖文件)
- [ ] 配置详情界面

### 阶段3: 界面优化 (Week 5)
- [ ] UI美化和用户体验优化
- [ ] 错误处理和用户反馈
- [ ] 设置界面和配置选项

### 阶段4: 打包发布 (Week 6)
- [ ] Windows/macOS打包配置
- [ ] 安装程序制作
- [ ] 测试和文档完善

## 项目结构

```
multi-conf-manager/
├── src/
│   ├── main.rs                 # 应用入口
│   ├── app.rs                  # Iced应用主逻辑
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── main_view.rs        # 主界面
│   │   ├── config_detail.rs    # 配置详情界面
│   │   └── components/         # UI组件
│   ├── core/
│   │   ├── mod.rs
│   │   ├── config_manager.rs   # 配置管理
│   │   ├── version_manager.rs  # 版本管理
│   │   └── file_manager.rs     # 文件操作
│   ├── database/
│   │   ├── mod.rs
│   │   ├── models.rs           # 数据模型
│   │   └── connection.rs       # 数据库连接
│   └── utils/
│       ├── mod.rs
│       └── helpers.rs          # 工具函数
├── assets/                     # 资源文件
├── migrations/                 # 数据库迁移
├── Cargo.toml                  # 项目配置
├── README.md                   # 项目说明
└── DESIGN.md                   # 设计文档 (本文件)
```

## 关键技术特性

### 安全特性
- 文件操作前自动备份
- 事务性版本应用 (失败时自动回滚)
- 文件路径验证和权限检查
- 内容完整性校验 (SHA-256)

### 性能优化
- 大文件内容预览限制 (前1KB)
- 数据库连接池
- 异步文件操作
- UI响应性保证

### 用户体验
- 拖拽添加配置文件
- 版本内容diff对比 (可选实现)
- 快捷键支持
- 深色/浅色主题 (可选实现)

## 风险和挑战

| 风险 | 影响 | 应对策略 |
|------|------|----------|
| Iced生态相对新兴 | 中 | 关注社区发展，准备备选方案 |
| 跨平台文件权限处理 | 中 | 充分测试，统一权限处理逻辑 |
| 大配置文件性能 | 低 | 流式处理，内容预览限制 |

## 结论

本设计采用 **Iced + Rust** 技术栈，在保证轻量级的同时提供良好的跨平台支持。通过合理的架构设计和模块化开发，可以实现一个高效、稳定的配置文件版本管理工具。

预计开发周期：**6周**  
预计打包大小：**5-15MB**  
目标用户体验：**简洁、快速、可靠**