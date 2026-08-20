# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目定位

**Aurora（极光）** —— Tauri 桌面壳，封装 DeepSeek Harness，把"启动 Node + 打开浏览器端口"的体验压缩成"双击图标"。

- **目标用户**：非技术普通用户；零配置、零浏览器、零终端。
- **核心差异（vs. 参考项目 [deepseek-harness-studio](../deepseek-harness-studio)）**：Electron + Chromium → Tauri 2 + 系统 WebView；复用宿主 Node → 内置便携 Node 22 LTS（M3）；新增智能插件推荐。
- **不做的事**：不重写 Harness、不重写插件中心协议、不重写 Preset Square 协议。`packages/plugin-center/contracts` 与 readiness line 协议与上游对齐。

详见 [docs/PRODUCT_DESIGN.md](docs/PRODUCT_DESIGN.md)。

## 当前阶段：M2（真实 DeepSeek Harness 接入）

M2 已把 mock sidecar 替换为真实 `@deepseek-ai/dsh@0.1.0-rc.7` CLI。Tauri shell 启动 → 派生 `dsh web --port 0` sidecar → 解析 readiness line → 主窗口 webview navigate 到 DeepSeek Harness 真实前端。production 打包（便携 Node 22 LTS + 离线 `node_modules`）放在 M3。

## 仓库布局（M2 实际）

```
apps/desktop/
  src/                     React + Vite 前端（M2 仅作为壳；M3 引入插件中心 UI）
    components/brand/      AuroraMark / SplashAurora / Lockup / MonochromeLockup
    components/harness/    HarnessShell（暂留空，主窗口 webview 直接承载 dsh 前端）
    components/settings/   SettingsPanel
    styles/aurora.css      设计令牌 + 极光动画关键帧
  public/                  splash.html（独立 splash 窗口的入口）
  src-tauri/
    src/
      main.rs              入口
      lib.rs               tauri::Builder、setup hook、双窗口状态机
      host_supervisor.rs   spawn_and_wait_for_ready（端口协议）
      readiness.rs         parse_readiness_line（与上游 host-supervisor.ts 对齐）
      splash_state.rs      Mutex<SetupState>，splash ↔ main 共享状态
    binaries/              sidecar 落地点（dsh-<host-triple>，由 stage-dsh-sidecar.sh 生成）
    capabilities/default.json
    tauri.conf.json
  package.json             @aurora/desktop
scripts/stage-dsh-sidecar.sh  把 @deepseek-ai/dsh 包装为 sidecar 三件套
docs/                      PRODUCT_DESIGN.md / AURORA_DESIGN_PHILOSOPHY.md
assets/                    aurora-icon*.png（最终图标源）
```

> M3：插件中心 UI 接入、自更新通道、便携 Node 22 LTS + 离线 `node_modules` 打包。

## 常用命令（M2）

```sh
# 安装（含 @deepseek-ai/dsh 及其 519 个传递依赖）
pnpm install
cargo --version                                  # 需要 Rust 1.78+

# 开发（派生真实 dsh web sidecar → 真实 DeepSeek Harness 前端）
pnpm run dev:desktop

# 同上的全链：先 stage dsh sidecar 到 src-tauri/binaries，再 tauri dev
pnpm run stage:sidecar
pnpm --filter @aurora/desktop run tauri dev

# 仅前端热重载（不开 Tauri 窗口）
pnpm --filter @aurora/desktop run dev

# 类型 / 编译快查
pnpm --filter @aurora/desktop run typecheck       # tsc --noEmit
cd apps/desktop/src-tauri && cargo check

# Rust 单元测试（含 readiness 解析）
cd apps/desktop/src-tauri && cargo test --lib

# 打包（macOS 当前平台）
pnpm --filter @aurora/desktop run tauri build
```

## 关键架构约束

1. **Harness 进程是 sidecar，不是 in-process**。Rust `host_supervisor` 派生 `dsh web --port 0`，沿用上游 readiness 协议 —— `dsh web: http://127.0.0.1:<port>/`，URL 必须 `127.0.0.1` 或 `localhost`、显式端口、pathname `/`、无 search / hash。修改前先读 `deepseek-harness-studio/apps/desktop/src/host-supervisor.ts` 的 `parseReadinessLine`。
2. **WebView 只能加载 loopback URL**。任何外链都通过 `tauri::api::shell::open` 走系统浏览器，**不要**在 webview 里直接 `window.open`。
3. **插件中心协议不可改**（M3 引入）。`packages/plugin-center/contracts` 是与上游 Electron 版共用的契约 —— renderer 只能提交 `pluginId + exactVersion + idempotencyKey`，Rust 端独占其余能力。
4. **dsh 启动参数固定为 `web --port 0`**。`--port 0` 让 OS 选空闲端口，readiness line 报回真实 URL。M3 若要固定端口，改 `host_supervisor.rs` 并同步 `capabilities/default.json` 的 `args`。
5. **双窗口状态机**：splash 始终 visible 直至 readiness；main 始终 hidden 直至 readiness。setup hook 只 `get_webview_window`，不重建（标签冲突会 panic）。
6. **品牌资产 = SVG + CSS 变量**。`--aurora-cream / --aurora-glacial / --aurora-deep` 是唯一颜色源；任何新组件禁止硬编码 `#xxxxxx`。
7. **Sidecar launcher 直接调宿主 Node**。M2 dev 阶段 launcher (`scripts/stage-dsh-sidecar.sh`) 写死 `${NODE:-node}` 路径，调用 `node_modules/@deepseek-ai/dsh/lib/bin.js`。M3 打包时需要把 Node 22 LTS 二进制和 `node_modules` 拷到 `src-tauri/resources/`，launcher 改为调用绝对路径。

## 编辑约定

- 仓库使用 pnpm workspace（前端 / 脚本）；Rust crate 当前是单 crate，归 `apps/desktop/src-tauri/`。M3 引入便携 Node 后会考虑拆出独立 Cargo workspace。
- Rust 命名遵循上游语义：`host_supervisor` / `readiness` 与 [deepseek-harness-studio/CLAUDE.md](../deepseek-harness-studio/CLAUDE.md) §"Repository layout" 一致。
- 文案双语：所有用户可见字符串走 i18n 字典，禁止硬编码中英（M3 接入）。
- 启动屏极光动效单独放在 `src/components/brand/SplashAurora.tsx`，与 Harness UI 解耦；不要在极光组件里引用 Harness 上下文。
- splash.html 入口加载 `/src/styles/aurora.css`（Vite dev server 路径），`<script type="module">` 通过 `@tauri-apps/api/core` 调 invoke。
- 不在 Aurora React 端直接 import `@deepseek-ai/dsh-*` 客户端包 —— 它们通过 dsh web 服务的 SPA 加载，避免 React 18/19 peer 冲突。

## 编辑这些说明

修改本文件前先读 [docs/PRODUCT_DESIGN.md](docs/PRODUCT_DESIGN.md)。当 §6 决策表发生变化（例如切换 shell 框架、引入新的 sidecar 渠道），同步更新本文件 §"关键架构约束"。