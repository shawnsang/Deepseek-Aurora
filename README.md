# Aurora（极光）

Aurora 是一个面向普通用户的 DeepSeek Harness 图形化桌面伴侣。

它把原本需要 Node.js、终端命令和浏览器地址的使用流程，收敛成一个桌面应用：安装 Aurora，双击图标，在专属窗口中直接使用 DeepSeek Harness。

> **下载即用，抬头即见。**

## Aurora 能做什么

### 一键使用 DeepSeek Harness

Aurora 会自动启动 Harness 运行环境，并在自己的桌面窗口中打开 Harness。用户不需要：

- 手动安装或配置 Node.js
- 在终端输入启动命令
- 查找本地随机端口
- 手动打开浏览器访问 `localhost`

Aurora 不重写 Harness 的核心能力，而是提供一个更简单、更适合普通用户的桌面入口。

### 插件中心

Aurora 内置插件中心，可以：

- 浏览 Awesome DSH Plugin 社区目录
- 按插件名称、分类和描述搜索
- 查看插件详情、能力、权限和风险提示
- 一键安装或卸载插件
- 在本地缓存插件目录，网络不可用时继续查看上次数据
- 点击刷新按钮获取最新目录

插件安装会写入 DeepSeek Harness 对应的 `web` profile。安装前建议查看插件来源、代码仓库和权限说明。

### 手动翻译插件说明

插件目录原始内容主要为英文。选择目标语言后，用户可以在单个插件卡片或详情页点击“译”按钮：

- 使用 DeepSeek Harness 配置的模型执行翻译
- 每次只翻译一个插件，避免一次请求消耗过多 token
- 翻译结果保存到本地缓存，后续不重复翻译
- 未翻译的插件继续显示原文
- 当前版本不会自动批量翻译，避免影响性能和产生不必要的 token 消耗

翻译功能需要 DeepSeek Harness 的模型配置可用；如果没有配置可用模型，插件原文仍然可以正常浏览。

## 适合谁

| 用户 | Aurora 帮助解决的问题 |
| --- | --- |
| 大学生和普通办公用户 | 不需要学习终端和本地服务启动方式 |
| 内容创作者 | 快速发现写作、总结、翻译和资料处理插件 |
| 程序员 | 快速查找 Git、代码审查、工具和模型相关插件 |
| 产品经理和研究人员 | 在一个窗口中使用 Harness，并按任务扩展能力 |
| 初次接触 AI 工具的用户 | 通过图形界面完成启动、搜索和安装 |

## 当前状态

当前版本已经具备：

- Tauri 2 桌面壳
- DeepSeek Harness sidecar 启动与窗口导航
- Awesome DSH Plugin 目录拉取、解析、缓存和离线回退
- 插件搜索、详情和推荐
- 插件安装与卸载
- `web` profile 自动识别
- 手动插件说明翻译与本地缓存
- macOS 当前平台的开发运行链路

以下能力仍在规划或完善中：

- Windows、Linux 正式安装包
- 内置便携 Node.js 的生产打包
- 首次启动向导
- 极光仪表盘和系统状态面板
- 工作流向导
- API Key 和模型配置中心
- 基于用户意图的智能插件推荐
- 自动更新和签名发布
- 移动端配套应用

## 开发运行

### 环境要求

- Node.js `>= 20.10`
- pnpm `>= 9`
- Rust 工具链，建议 Rust `1.78+`
- macOS、Windows 或 Linux 的 Tauri 系统依赖

### 安装依赖

```sh
pnpm install
```

### 启动桌面应用

```sh
pnpm run dev:desktop
```

该命令会启动 Tauri 桌面窗口，并派生 DeepSeek Harness sidecar。首次启动可能需要一些时间准备依赖和插件 profile。

### 常用检查

```sh
pnpm --filter @aurora/desktop run typecheck
cd apps/desktop/src-tauri && cargo check
cd apps/desktop/src-tauri && cargo test --lib
```

### 打包

```sh
pnpm run build:desktop
```

## 插件安装说明

Aurora 会优先使用 DeepSeek Harness 的 `web` profile：

```text
~/.dsh/profiles/web/
```

如果没有找到 profile，Aurora 会提示先启动 Harness 以初始化 profile。安装的插件由 dsh 管理，并不由 Aurora 私自复制到未知目录。

插件安装需要网络访问插件仓库和包管理源。安装失败时，请检查：

1. Harness 是否已经成功启动
2. `~/.dsh/profiles/` 下是否存在 profile
3. 当前网络是否能够访问插件仓库
4. 插件是否声明了有效的 dsh bundle
5. 终端中的 pnpm 是否可用

## 数据与隐私

Aurora 当前会在应用数据目录中保存：

- Awesome DSH Plugin 目录缓存
- 插件说明翻译缓存
- 缓存的更新时间和源 ETag

插件目录和插件翻译请求会访问网络。翻译请求使用 DeepSeek Harness 当前配置的模型；请根据自己的 API Key 和服务配置判断是否允许发送插件描述内容。

Aurora 不会把用户的 Harness 对话内容上传给插件中心推荐服务。未来如果加入基于用户意图的推荐功能，将明确区分本地分析和需要模型调用的功能。

## 视觉语言

Aurora 的视觉设计名为 **Luminous Meridian**：

- 灵感来自极光与深海的交界
- 使用冰川绿、深海蓝和暖纸张色
- 强调留白、节制和清晰层级
- 避免传统的“AI 蓝”、紫色光晕和过度动画
- 品牌图形使用一笔连续的有机曲线

## 项目地址

- GitHub：`git@github.com:shawnsang/Deepseek-Aurora.git`
- 产品与开发说明：[`docs/PRODUCT_SPECIFICATION.md`](docs/PRODUCT_SPECIFICATION.md)
- 视觉设计理念：[`docs/AURORA_DESIGN_PHILOSOPHY.md`](docs/AURORA_DESIGN_PHILOSOPHY.md)

## 许可证

许可证策略和第三方依赖声明将在正式发布前补充。
