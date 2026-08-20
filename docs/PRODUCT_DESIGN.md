# Aurora (极光) · 产品设计文档

> Status: Draft v0.1 — 2026-08-19

## 1. 命名与定位

- **英文名**：Aurora
- **中文名**：极光
- **Slogan**："下载即用，抬头即见" —— 极光是自然界最"开箱即用"的奇迹，不需要任何观测设备，抬头即见。
- **目标用户**：普通用户（不具备命令行 / 浏览器端口 / 终端知识的非开发者）。
- **核心承诺**：安装后双击图标，即可在专属窗口内直接使用 DeepSeek Harness，无需手动启动 Node 服务、无需打开 `http://127.0.0.1:xxxx`。

## 2. 与参考项目的差异（vs. deepseek-harness-studio）

| 维度 | deepseek-harness-studio（Electron 桌面端） | **Aurora（Tauri 桌面端）** |
| --- | --- | --- |
| Shell | Electron 42 + Chromium | Tauri 2 + 系统 WebView（macOS WKWebView / Windows WebView2 / Linux WebKitGTK） |
| 二进制体积 | ≥ 150 MB（含 Chromium） | 目标 ≤ 30 MB（仅含 WebView 桥） |
| 内置 Node | 复用系统 Node（依赖 Electron Node 模式） | **默认打包便携 Node.js**（`node-v22.x-aurora-<plat>`），用户无需安装 |
| Harness 运行时 | 通过 `electron-updater` + `dsh` CLI 子进程 | 通过 Tauri **sidecar** + 内嵌 `dsh` CLI 子进程（同一 readiness 协议） |
| 插件中心 | 已有完整的操作日志 / 恢复 / 校验闭环 | **沿用** `@deepseek-ai/dsh-plugin-center-contracts` 协议 + Rust 侧实现的 fetcher / verifier |
| 智能推荐 | 未实现 | **新增** —— 基于用户意图 + 当前 UI 语种，提供插件推荐 |
| 视觉风格 | 跟随 Harness 自身 UI | 启动屏动态极光特效；主界面沿用 Harness UI 风格保持一致 |

> 设计原则：**Aurora 不重写 Harness，只重写"壳"**。`packages/plugin-center/contracts`、`packages/preset/*` 的协议层在两边通用；差异点只在 Electron → Tauri 的桥接层、便携 Node 分发、推荐引擎三处。

## 3. 核心功能

### 3.1 一键启动的 Harness 窗口
- 用户双击 Aurora 图标 → Tauri 主进程启动。
- Rust 后台 spawn 一个 sidecar 子进程（便携 Node + 内嵌 `dsh` CLI），命令形如：
  ```
  <resource_dir>/node/aurora-node <resource_dir>/dsh/bin.js web --port=0 --bind=127.0.0.1
  ```
- 子进程 stdout 输出形如 `dsh web: http://127.0.0.1:51234/` 的 readiness line（沿用参考项目 `host-supervisor.ts` 的协议）。
- Rust 解析该 URL → 创建 Tauri WebView 窗口 → `window.navigate(ready_url)`。
- 窗口关闭即隐藏到托盘；托盘菜单提供"显示窗口 / 退出"。
- 退出时按 bounded grace period 终止 Host 子进程。

### 3.2 插件中心（Plugin Center）
- 复用参考项目的三层协议：
  - `packages/plugin-center/contracts` —— JSON Schema 校验过的 catalog / preflight / operation 请求；
  - Rust 侧实现：`catalog fetcher`、`artifact downloader / verifier`、`profile snapshot / lock`、`operation journal`、`runtime verifier`；
  - Tauri webview 渲染：列表、详情、安装向导、运行证据展示。
- **关键差异**：把 Electron 主进程职责迁移到 Tauri Rust 侧，利用 Tauri 的 IPC + 命令（`#[tauri::command]`）暴露给前端。
- 安装流程：Renderer 仅能提交 `pluginId + exactVersion + idempotencyKey`；其余由 Rust 端独占。

### 3.3 智能插件推荐（新增）
- **触发位置**：插件中心 Tab 顶部新增「我想做……」输入框；主对话窗口的工具栏下拉"需要新能力？"同样入口。
- **输入**：用户的自然语言意图（如"我想把这段会议录音转成纪要"）。
- **处理管线**：
  1. 前端采集当前 UI 语种（`zh-CN` / `en-US`）。
  2. 调本地 LLM（本机对话上下文，零外发）或 `dsh` 自身的工具调用做意图分类。
  3. 与本地缓存的插件 catalog 向量做相似度匹配（轻量：`@xenova/transformers` 离线 embedding，或关键词 + 标签层级匹配作为 fallback）。
  4. 返回 Top-N 推荐卡片：插件名 + 一句话说明（**按当前语种**） + 能力类型标签 + 「安装」按钮。
- **语种感知**：所有文案走 i18n 字典；catalog detail 的 `description` / `tags` 是按语种分桶的字段；推荐理由模板也按语种渲染。
- **隐私**：意图分类与 embedding 完全在本地完成；不向任何第三方服务上传用户输入。

### 3.4 多语种界面
- 主语言：中文（简体）/ English，双语切换。
- 插件元数据（名称、简介、详情页）按语种字段独立展示，缺省回退到英文。
- 启动屏极光动画文案、托盘菜单、错误提示均双语。

## 4. 架构总览

```
┌─────────────────────────────────────────────────────────────┐
│                      Aurora (Tauri 2)                        │
├─────────────────────────────────────────────────────────────┤
│  WebView (Aurora 主窗口)                                      │
│   ┌────────────────────────────────────────────┐            │
│   │  Web frontend (React + Vite)               │            │
│   │   · 主对话窗口（harness-client-web 渲染）   │            │
│   │   · 插件中心 Tab                            │            │
│   │   · 「我想做……」推荐条                       │            │
│   └─────────────┬──────────────────────────────┘            │
│                 │ Tauri IPC (invoke / emit)                   │
├─────────────────┼────────────────────────────────────────────┤
│  Rust 后端 (Tauri main)                                       │
│   ┌─────────────────────────────────────────────┐            │
│   │  host_supervisor    （spawn / readiness /    │            │
│   │                       shutdown）             │            │
│   │  plugin_center::                              │            │
│   │    catalog_fetcher / artifact_verifier /     │            │
│   │    profile_lock / operation_journal /        │            │
│   │    runtime_verifier / recovery_controller    │            │
│   │  recommendation::                             │            │
│   │    intent_classifier / embedding_index /      │            │
│   │    locale_router                              │            │
│   │  updater  （tauri-updater 自托管 channel）    │            │
│   └─────────────┬───────────────────────────────┘            │
│                 │ tokio async + std::process                  │
├─────────────────┼────────────────────────────────────────────┤
│  Sidecar 子进程                                                │
│   <bin>/node/aurora-node <bin>/dsh/bin.js web                │
│      ↓                                                        │
│   loopback http://127.0.0.1:<random-port>/                   │
└─────────────────────────────────────────────────────────────┘
```

## 5. 目录结构（建议）

```
aurora/
├── apps/
│   └── desktop/                    # Tauri 壳 (Rust + 前端)
│       ├── src-tauri/              # Rust 主进程 + 插件中心 + 推荐
│       │   ├── src/main.rs
│       │   ├── src/host_supervisor.rs
│       │   ├── src/plugin_center/  # 与参考项目同名目录的 Rust 版
│       │   ├── src/recommendation/
│       │   ├── src/updater.rs
│       │   └── resources/
│       │       ├── node/           # 便携 Node 二进制（按平台分发）
│       │       └── dsh/            # 打包后的 @deepseek-ai/dsh CLI
│       └── ui/                     # Web frontend (React + Vite)
│           ├── src/
│           │   ├── harness/        # 嵌入 harness-client-web 组件
│           │   ├── plugin-center/
│           │   └── recommendation/
│           └── vite.config.ts
├── packages/                       # 与上游对齐的协议层（git submodule 或 vendor）
│   └── plugin-center-contracts/    # 直接复用参考项目的同包
├── docs/
│   ├── PRODUCT_DESIGN.md           # 本文档
│   ├── ARCHITECTURE.md
│   ├── PLUGIN_CENTER.md
│   └── RECOMMENDATION.md
├── scripts/
│   ├── stage-runtime.ts            # 把 Node + dsh + contracts 拼装进 resources/
│   └── build-sidecar-bundle.ts     # 跨平台 Node 下载 + 签名
├── Cargo.toml                      # workspace 根
└── package.json                    # pnpm workspace 根
```

## 6. 关键技术决策

| 决策点 | 选择 | 理由 |
| --- | --- | --- |
| Shell 框架 | Tauri 2.x | 二进制小、WebView 跨平台、权限模型清晰 |
| 内置 Node | Node 22.x LTS portable（不依赖宿主） | 上游 dsh CLI 要求 `^22.19 \|\| >=24`，便携版稳定可控 |
| Node 分发 | tauri-bundler 的 sidecar resource + 平台矩阵 zip | 与 Tauri 升级通道、原生签名同管线 |
| 进程间通信 | Tauri IPC（typed command + event） | 前端只能调白名单命令；主进程是 plugin center 的唯一权威 |
| 推荐 embedding | 默认关闭，按需下载；fallback 为关键词 + 标签匹配 | 首启快、可离线、隐私可控 |
| 自动更新 | tauri::updater（自托管 generic provider） | 与上游 Electron 版本同语义（OSS / S3 / 自建 HTTP 均可） |
| i18n | react-i18next + 字典文件 | 与上游保持一致 |
| 安装包格式 | macOS: DMG + ZIP；Windows: NSIS；Linux: AppImage | 沿用上游经验 |

## 7. 与参考项目的复用清单

Aurora 不重写以下内容，直接复用：

- `packages/plugin-center/contracts/` —— JSON Schema / 解码器 / 不变量（Rust 侧重写逻辑、协议不变）。
- `packages/preset/*` —— Preset Square 协议（URL 白名单 / 字段白名单）。
- `apps/web/src` 主对话 UI 通过 iframe / Web Component 嵌入（host 协议不变），或直接 npm install `@deepseek-ai/dsh-web-frontend`。
- readiness line 协议（`dsh web: http://127.0.0.1:<port>/`）。
- 操作日志（journal）的"序列化、互斥、幂等键、断点恢复"语义。
- 插件 capability seam（Service Definition / Provider / Consumer）的命名约定（只移植到 Rust trait + serde）。

## 8. 风险与缓解

| 风险 | 影响 | 缓解 |
| --- | --- | --- |
| WebView 渲染差异（WKWebView vs WebView2 vs WebKitGTK） | UI 在某个平台出现像素级差异 | 主对话 UI 沿用上游 React + Vite，自有 Aurora UI 仅出现在启动屏与插件中心；CI 用 Playwright 三平台截图对比 |
| Tauri sidecar 跨平台 Node 二进制分发 | 安装包体积膨胀 | Node portable 二进制按平台拆分；只打当前平台对应的那一份进 installer；其他平台放在 updater channel 的 metadata 里按需下载 |
| 推荐引擎首启延迟 | 用户首次打开插件中心看到 spinner | 默认走关键词匹配（< 50 ms），embedding 模型首次使用时后台下载并缓存 |
| 插件中心的状态机比参考项目更复杂（Rust 实现） | 重写引入 bug | **操作日志、recovery、runtime verifier 三件套** 必须与上游一一对应；引入 snapshot test 对齐 Rust 与 TS 实现 |
| 上游 dsh CLI 接口变化 | Aurora 启动失败 | 在 `bin.js` 前加一个 thin shim 层做版本协商；CI 每日跑上游 main 分支的 smoke test |

## 9. 里程碑

| 阶段 | 交付物 |
| --- | --- |
| M1（2 周） | Tauri 壳 + sidecar 启动 Harness 窗口；无插件中心、无推荐 |
| M2（2 周） | 插件中心 MVP：列表 / 详情 / 安装；复用上游 contracts |
| M3（1 周） | 多语种 UI + 启动屏极光动效 |
| M4（2 周） | 智能推荐（关键词版 + 语种感知） |
| M5（1 周） | 自动更新通道 + 签名 |
| M6（1 周） | 全平台打包（macOS arm64 / Windows x64 / Linux AppImage） |

## 10. 后续待讨论

- 是否需要把 Aurora 的 Rust 源码以 patch layer 的方式贡献回上游 `apps/desktop`？目前定位是"Tauri 版桌面端"，与 Electron 版并行。
- 推荐引擎是否要支持用户自训练（用户标记"我喜欢 / 不喜欢"以微调推荐）？v0.1 不做。
- 是否支持移动端（iOS / Android）？Tauri 2 已支持，但 v0.1 范围仅桌面端。