# Aurora（极光）产品说明书

> 面向产品、设计、客户端和 Rust 开发团队
>
> 文档状态：v0.2 Draft
>
> 更新日期：2026-08-20

## 1. 产品定义

Aurora 是 DeepSeek Harness 的图形化桌面伴侣，不是对 Harness 核心能力的重写，也不只是一个插件管理器。

Aurora 的核心任务是把以下复杂链路隐藏起来：

```text
安装运行时 → 启动 Node / dsh → 等待本地端口 → 打开浏览器 → 配置插件 → 理解插件说明
```

对用户呈现为：

```text
双击 Aurora → 在专属窗口使用 Harness → 在插件中心扩展能力
```

### 1.1 产品使命

让 AI 工具的复杂底层消失在极光之下，只保留一个直接、美观、可理解、可恢复的使用界面。

### 1.2 核心承诺

1. **零终端**：普通用户不需要记忆 `dsh web`、端口或 pnpm 命令。
2. **零浏览器地址**：Harness 运行在 Aurora 的专属窗口中。
3. **零重复配置**：运行时、插件目录、翻译结果和 profile 状态尽量复用。
4. **可解释安装**：安装前展示来源、能力、权限和风险，失败时说明具体原因。
5. **可离线查看**：目录请求失败时使用已缓存目录或内置 mock 数据。

## 2. 用户与场景

### 2.1 目标用户

- 不熟悉 Node.js、命令行和本地端口的普通用户
- 希望直接使用 AI 工作台的学生、研究人员和内容创作者
- 想快速扩展 Harness 能力、但不想手工查找插件的开发者
- 需要把 Harness 封装成稳定桌面入口的组织或个人

### 2.2 典型场景

| 场景 | 用户目标 | Aurora 行为 |
| --- | --- | --- |
| 首次启动 | 直接使用 Harness | 启动 sidecar，解析 readiness line，导航主窗口 |
| 查找能力 | 找到 Git、模型、浏览器或工作流插件 | 展示目录、分类、搜索和推荐结果 |
| 安装插件 | 不输入命令完成安装 | 自动选择 `web` profile，调用 dsh plugin 管理流程 |
| 了解插件 | 判断是否值得安装 | 显示描述、能力、权限、风险和来源 |
| 语言障碍 | 看懂英文插件说明 | 用户点击“译”后单插件翻译并缓存 |
| 网络异常 | 继续查看已有目录 | 使用缓存快照，展示离线状态 |

## 3. 功能范围

### 3.1 已实现功能

#### Harness 桌面壳

- Tauri 2 + React + Vite + TypeScript
- Rust sidecar supervisor
- 启动 `dsh web --port 0`
- 解析 `dsh web: http://127.0.0.1:<port>/`
- 主窗口导航到 Harness loopback URL
- 原生菜单打开插件中心
- 主窗口启动期间显示轻量过渡页
- 已移除独立 splash window，避免增加启动干扰

#### Awesome DSH Plugin 目录

- 目录源：Awesome DSH Plugin README
- HTTPS 拉取
- `If-None-Match` / ETag 缓存
- 15 秒请求超时
- 2 MiB body 上限
- Markdown 分类和列表解析
- 20 个分类 slug 映射
- 原子写入本地 JSON 缓存
- 24 小时缓存有效期
- 网络失败时使用 stale cache
- 无缓存、无网络时使用 bundled mock catalog

缓存路径：

```text
<app_data_dir>/plugin-center/awesome-catalog-v1.json
```

#### Plugin Center

- 插件列表和详情
- 关键词搜索和推荐排序
- 分类能力映射
- 版本、发布者、能力、权限、风险信息
- 安装、卸载和结果提示
- profile 自动识别
- 优先写入 `$DSH_HOME/profiles/web/`
- 没有 profile 时展示可操作错误提示

#### 手动翻译

- 语言来源默认跟随系统 `navigator.language`
- 支持语言：en、zh-CN、zh-TW、ja、ko、fr、de、es
- 单插件手动翻译
- 翻译请求通过 `dsh --profile headless`
- 使用 Harness 配置的模型和认证
- 解析 JSON 翻译结果
- 本地缓存翻译结果
- ETag 变化时清理旧目录翻译
- 未翻译时显示原文
- **禁止后台自动批量翻译**

翻译缓存路径：

```text
<app_data_dir>/plugin-center/translations-v1.json
```

### 3.2 暂不实现或后续实现

- 首次启动三步引导
- API Key 图形化配置中心
- 模型选择和用量仪表盘
- 安装操作日志、恢复、锁文件和 runtime verifier 的完整闭环
- 基于自然语言意图的插件推荐
- 插件评分、收藏和反馈学习
- 自动更新和签名发布
- Windows / Linux 生产打包
- 便携 Node.js 22 生产分发
- 移动端远程任务查看

## 4. 产品交互原则

### 4.1 对普通用户隐藏实现细节

用户不需要理解：

- sidecar
- readiness line
- ETag
- dsh profile
- pnpm workspace
- Tauri IPC

这些信息只能在诊断详情、开发日志或高级设置中出现。

### 4.2 错误必须可行动

错误信息必须回答：

1. 发生了什么
2. 是否影响当前数据
3. 用户下一步应该做什么

例如：

```text
未找到 DeepSeek Harness profile。
请先启动一次 Harness，Aurora 会自动创建 web profile，然后重试安装。
```

不要只显示：

```text
error: no profiles
```

### 4.3 翻译必须由用户触发

翻译不是插件列表进入时的隐式副作用。必须满足：

- 用户主动点击“译”
- 一次只提交一个插件
- 翻译中有明确状态
- 失败不影响原文显示
- 已缓存结果不重复消耗模型请求

### 4.4 网络失败不阻断浏览

目录加载失败时：

- 有新鲜缓存：正常显示，并标记缓存来源
- 有过期缓存：正常显示，提示离线快照
- 没有缓存：显示 mock catalog，明确标记为内置数据

## 5. 技术架构

```text
┌──────────────────────────────────────────────────────────┐
│ Aurora Tauri 2                                           │
├──────────────────────────────────────────────────────────┤
│ React WebView                                            │
│  ├─ Harness 过渡页                                       │
│  ├─ PluginCenter                                         │
│  └─ 翻译语言选择 / 手动翻译按钮                          │
│                  │ Tauri invoke                         │
├──────────────────┼───────────────────────────────────────┤
│ Rust Backend     │                                       │
│  ├─ host_supervisor                                      │
│  ├─ readiness                                           │
│  ├─ awesome_catalog                                      │
│  ├─ plugin_center                                        │
│  └─ translation                                          │
│                  │ sidecar / filesystem / network       │
├──────────────────┼───────────────────────────────────────┤
│ dsh sidecar       │                                       │
│  ├─ dsh web --port 0                                     │
│  └─ dsh plugin --profile web add/remove <package>       │
└──────────────────────────────────────────────────────────┘
```

### 5.1 关键模块

| 模块 | 职责 |
| --- | --- |
| `host_supervisor.rs` | 启动 dsh sidecar、读取 stdout、等待 readiness |
| `readiness.rs` | 解析并校验 Harness URL |
| `awesome_catalog.rs` | 拉取、解析、缓存 Awesome DSH Plugin 目录 |
| `plugin_center.rs` | 目录到 UI 数据映射、搜索、安装、卸载、profile 选择 |
| `translation.rs` | 翻译请求、JSON 解析、翻译缓存、locale 规范化 |
| `PluginCenter.tsx` | 列表、详情、语言选择、手动翻译和状态展示 |
| `aurora.css` | Aurora 设计令牌和插件中心 UI 样式 |

### 5.2 权限边界

- Renderer 不能直接运行 shell 命令
- Renderer 不能决定任意安装路径
- Renderer 只能调用 `invoke_handler` 白名单命令
- Rust 负责选择 dsh profile
- Rust 负责执行插件安装 / 卸载
- 外部 Harness 只允许 loopback URL 导航
- 任何新的 shell 参数都必须同步 capability 配置

## 6. 关键数据结构

### 6.1 AwesomeEntry

```rust
pub struct AwesomeEntry {
    pub id: String,
    pub name: String,
    pub url: String,
    pub category: String,
    pub category_label: String,
    pub description: String,
}
```

### 6.2 TranslationCache

```json
{
  "locale": "zh-CN",
  "source_etag": "catalog-etag",
  "entries": {
    "owner/repo": {
      "name": "本地化名称",
      "description": "本地化描述",
      "updated_at_ms": 0
    }
  }
}
```

缓存规则：

1. catalog ETag 变化：清空翻译 entries
2. locale 变化：清空当前 locale entries
3. 翻译不存在：显示英文原文
4. 翻译成功：写入 JSON 后立即更新 UI
5. 翻译失败：保留原文，不阻塞安装

## 7. 核心流程

### 7.1 启动流程

```text
Tauri setup
  ↓
启动 binaries/dsh
  ↓
传入 web --port 0
  ↓
监听 stdout
  ↓
解析 readiness line
  ↓
保存 host_url
  ↓
主 WebView navigate(loopback URL)
```

### 7.2 目录加载流程

```text
读取本地 cache
  ↓
未过期且非强制刷新？直接返回
  ↓ 否
带 If-None-Match 拉取 README
  ↓
304 → 保留缓存
200 → 解析 Markdown → 原子写入
失败 → stale cache / mock fallback
```

### 7.3 插件安装流程

```text
用户点击安装
  ↓
Rust 根据 id 查找 catalog URL
  ↓
扫描 $DSH_HOME/profiles/
  ↓
优先选择 web
  ↓
dsh plugin --profile web add <url>
  ↓
捕获 stdout / stderr / exit code
  ↓
转换为 InstallResult
  ↓
更新卡片 installed 状态
```

### 7.4 手动翻译流程

```text
用户选择语言
  ↓
显示原文，不自动请求模型
  ↓
用户点击某个插件的“译”
  ↓
读取翻译缓存
  ↓
缓存命中 → 直接显示
  ↓ 未命中
调用 dsh --profile headless
  ↓
解析 {name, description}
  ↓
写入 translations-v1.json
  ↓
更新当前卡片和详情页
```

## 8. 迭代路线图

### M0：当前基础能力

目标：让项目可运行、可验证。

- [x] Tauri 桌面壳
- [x] dsh sidecar 启动
- [x] Harness readiness 导航
- [x] Awesome catalog fetch / parse / cache
- [x] 插件搜索和详情
- [x] 插件安装 / 卸载
- [x] dsh profile 自动选择
- [x] 手动翻译和缓存
- [x] 移除自动批量翻译

验收标准：

- `pnpm run dev:desktop` 可启动
- Harness readiness 可解析
- 目录网络失败时 UI 不崩溃
- 点击安装不会出现缺失 profile 的原始错误
- 未点击“译”不会触发模型请求

### M1：运行时和安装可靠性

目标：让普通用户可以稳定安装并长期使用。

- [ ] 便携 Node.js 22 打包
- [ ] dsh sidecar 版本探测和启动诊断
- [ ] pnpm / profile 环境自检
- [ ] 安装操作日志
- [ ] 安装超时、取消和重试
- [ ] 插件安装结果校验
- [ ] 失败恢复和回滚
- [ ] 主窗口关闭时安全终止 sidecar

### M2：普通用户引导

目标：让第一次启动不需要阅读文档。

- [ ] 三步首次启动向导
- [ ] 检测模型 / API Key / 网络状态
- [ ] 解释 DeepSeek Harness 和 Aurora 的关系
- [ ] 解释插件权限与风险
- [ ] 空目录引导和示例任务
- [ ] 诊断报告导出

建议三步：

1. **欢迎使用 Aurora**：说明它会在专属窗口中启动 Harness
2. **连接模型**：检查 Harness 模型配置
3. **开始使用**：进入 Harness，并推荐少量安全插件

### M3：插件体验

目标：从“目录 + 安装”升级为“理解 + 选择 + 管理”。

- [ ] 插件收藏
- [ ] 已安装 / 可更新 / 失败状态筛选
- [ ] 安装前置检查
- [ ] 权限分级和确认页
- [ ] changelog 和版本历史
- [ ] 插件来源可信度展示
- [ ] 手动翻译按钮的错误重试和缓存管理

### M4：智能推荐

目标：帮助用户表达目标，而不是搜索插件名称。

- [ ] “我想做……”入口
- [ ] 关键词 + 分类标签推荐
- [ ] 推荐理由
- [ ] 用户角色模板：写作者、程序员、学生、研究人员
- [ ] 推荐结果使用当前 UI 语言
- [ ] 默认本地分析，不自动上传用户输入
- [ ] 推荐相关模型请求必须显式征得用户同意

### M5：发布与更新

目标：形成可分发的跨平台产品。

- [ ] macOS arm64 / x64 安装包
- [ ] Windows 10+ 安装包
- [ ] Linux AppImage
- [ ] Tauri updater
- [ ] 包签名和校验
- [ ] 崩溃日志和版本诊断
- [ ] 自动迁移缓存和 profile 数据

## 9. 非功能要求

### 性能

- 启动后尽快显示可交互窗口
- 目录缓存读取不阻塞 UI
- 搜索响应目标小于 150 ms
- 不得在进入插件中心时批量调用模型
- 单个翻译请求独立执行，不阻塞列表滚动和安装

### 可靠性

- 网络请求有超时和 body 上限
- 缓存原子写入
- 目录解析失败不得覆盖旧缓存
- sidecar 异常退出要有可见提示
- 安装失败必须保留原始 stderr 的可诊断信息

### 安全

- 只允许 HTTPS 目录源
- WebView 只加载 loopback Harness URL
- 不把 API Key 写入目录缓存或日志
- 安装命令参数必须通过 Tauri capability 限制
- 插件安装前展示来源和风险提示
- 不执行 README 中未经验证的 shell 命令

### 可观测性

开发日志应包含：

- sidecar 启动和退出
- readiness 解析结果
- catalog 请求状态和缓存来源
- plugin profile 选择结果
- plugin install / uninstall exit code
- translation 请求状态

生产日志不得包含：

- API Key
- 完整用户对话内容
- 未经用户同意的敏感输入

## 10. 测试策略

### Rust 单元测试

覆盖：

- readiness line 解析
- Markdown 分类解析
- 空目录和未知分类
- ETag 和缓存 source 状态
- profile 选择
- 推荐排序
- 翻译 locale 规范化
- 翻译 JSON 解析
- 缓存失效

### 前端测试

覆盖：

- 语言切换不会自动触发翻译
- 点击“译”只请求当前插件
- 翻译失败显示原文
- 翻译成功更新卡片和详情
- 安装失败显示可行动提示
- stale cache banner
- no profile banner

### 手工验收

1. 没有 API Key 时打开插件中心，不能自动触发翻译请求。
2. 切换到中文后，插件仍显示英文原文，并出现“译”按钮。
3. 点击一个插件的“译”，只有该插件发送 headless 请求。
4. 重启应用后，该插件的翻译从本地缓存恢复。
5. 修改 catalog ETag 后，旧翻译不继续冒充新内容。
6. 删除 `~/.dsh/profiles/web` 后，安装按钮显示友好提示。
7. 网络断开后，目录仍可从 stale cache 显示。

## 11. 产品决策记录

### 不自动翻译插件列表

决定：插件中心不再对所有插件执行后台自动翻译。

原因：

- 插件目录规模较大，后台翻译会影响性能
- 无法预估 token 消耗
- 用户可能只查看少量插件，没有必要翻译全部内容
- 模型请求属于用户可感知的外部成本，必须显式触发

替代方案：

- 语言切换只改变显示目标语言
- 未翻译时保留英文原文
- 用户点击“译”后只翻译一个插件
- 结果持久化，避免重复消耗

### 不在 Aurora 中重写 Harness

Aurora 的价值在于：

- 桌面入口
- 运行时封装
- 插件发现和管理
- 面向普通用户的引导与解释

Harness 的对话、模型和工具运行能力应继续由上游维护，避免形成长期分叉。

## 12. 开发命令

```sh
pnpm install
pnpm run dev:desktop
pnpm --filter @aurora/desktop run typecheck
cd apps/desktop/src-tauri && cargo check
cd apps/desktop/src-tauri && cargo test --lib
pnpm run build:desktop
```

## 13. 相关文档

- 用户入口：[`README.md`](../README.md)
- 视觉理念：[`AURORA_DESIGN_PHILOSOPHY.md`](AURORA_DESIGN_PHILOSOPHY.md)
- 早期产品设计草案：[`PRODUCT_DESIGN.md`](PRODUCT_DESIGN.md)
