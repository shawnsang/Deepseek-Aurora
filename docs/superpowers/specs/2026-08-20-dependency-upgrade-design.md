# Aurora 依赖全面升级设计

## 背景

Aurora 当前同时使用 pnpm workspace 与 Tauri/Rust crate。用户要求将所有依赖升级到最新稳定版本，以减少已知漏洞影响，并在升级产生兼容性变化时保持项目可构建、可测试。

## 范围

- 根目录和 `apps/desktop` 的 JavaScript 依赖与开发依赖。
- `pnpm-lock.yaml` 以及 workspace 解析结果。
- `apps/desktop/src-tauri/Cargo.toml` 的直接 Rust 依赖和 `Cargo.lock` 的可更新传递依赖。
- 因主版本升级导致的必要兼容性修复，仅限依赖 API、构建配置或 sidecar 启动链路。

不改变 Aurora 的产品功能、readiness line 协议、Tauri 双窗口状态机、WebView loopback 限制或插件中心协议。

## 方案

采用全面升级到最新稳定大版本的方案，而不是只更新补丁版本。升级时排除预发布版本；如果最新版本与 `@deepseek-ai/dsh` sidecar、Node 引擎要求或 Tauri 2 约束不兼容，则保留最后一个兼容稳定版本，并记录原因。

### JavaScript

1. 确认可用的 Node/pnpm 工具链。
2. 查询并更新根目录与桌面应用 manifest 中的直接依赖。
3. 重新生成并校验 `pnpm-lock.yaml`。
4. 检查 React、Vite、TypeScript、Tauri API/CLI 以及 dsh staging 脚本的 breaking changes。

### Rust

1. 更新直接依赖的稳定版本约束。
2. 使用 Cargo 更新锁文件中的传递依赖。
3. 检查 Tauri 插件 API、reqwest TLS 配置和编译器要求。

## 验证标准

- `pnpm install --frozen-lockfile` 成功。
- 桌面前端 typecheck/build 成功。
- `cargo check` 和 `cargo test --lib` 成功。
- `pnpm audit` 的生产依赖与全量结果已检查。
- 若环境提供 `cargo audit`，执行并检查结果。
- sidecar staging 脚本仍使用固定的 `web --port 0` 启动语义。

漏洞无法通过直接升级消除时，必须报告受影响包、依赖路径、漏洞严重性及可行的缓解措施，不得声称漏洞已全部修复。

## 变更边界

只提交依赖 manifest、锁文件、升级所需的兼容性代码/配置和本设计文档。升级过程中发现的无关重构或功能需求另行处理。
