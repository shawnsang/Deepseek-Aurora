//! Plugin Center — primary awesome-dsh-plugin catalog, bundled mock fallback.
//!
//! Source of truth: <https://github.com/awesome-dsh-plugin/awesome-dsh-plugin>.
//! The renderer-facing JSON shape (`Plugin` / `PluginDetail` /
//! `InstallResult`) is unchanged from M2 — only the producer changed from
//! a hardcoded list to a fetched + parsed README that reuses
//! `awesome_catalog` for fetch / parse / cache.
//!
//! The bundled `mock_catalog()` is the **offline fallback** — it's only
//! surfaced when the awesome cache is empty AND the fetch fails. Eight
//! entries kept around so the UI has something coherent to show before
//! the first successful refresh.
//!
//! Install / uninstall route through the `dsh` sidecar:
//!   * install   → `dsh plugin add <github-url>`
//!   * uninstall → `dsh plugin remove <id>`
//!
//! Mock entries (id starts with `com.aurora.` or `com.deepseek.`) don't
//! correspond to real dsh plugins; install/uninstall return a synthetic
//! success so the UI flow is testable end-to-end.

use crate::awesome_catalog::{self, AwesomeEntry};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::Manager;
use tauri_plugin_shell::process::CommandEvent as ShellEvent;
use tauri_plugin_shell::ShellExt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Capability {
    Agent,
    Tool,
    ModelProvider,
    Skill,
    Filesystem,
    Subprocess,
    Network,
    Host,
    Client,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    pub category: String,
    pub version: String,
    pub publisher: String,
    pub verified: bool,
    pub installed: bool,
    pub capabilities: Vec<Capability>,
    pub keywords: Vec<String>,
    pub icon_gradient: [String; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDetail {
    #[serde(flatten)]
    pub summary: Plugin,
    pub changelog: String,
    pub permissions: Vec<String>,
    pub risk_level: String,
    pub risk_summary: String,
    pub downloaded: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallResult {
    pub plugin_id: String,
    pub version: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshResult {
    pub entry_count: usize,
    /// `"fresh"` | `"cached"` | `"stale-cache"` | `"empty"`
    pub source: String,
    pub generated_at_ms: i64,
}

/// Result of a `dsh plugin ...` invocation — kept private; the renderer
/// only ever sees `InstallResult`.
struct DshInvocation {
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
}

// ── bundled mock catalog (offline fallback) ───────────────────────────

pub fn mock_catalog() -> Vec<Plugin> {
    vec![
        Plugin {
            id: "com.aurora.git-commit-writer".into(),
            name: "提交信息工匠".into(),
            name_en: "Git Commit Writer".into(),
            description: "根据 diff 自动生成符合 Conventional Commits 规范的中文提交信息。".into(),
            description_en: "Generates Conventional Commits-style Chinese commit messages from diffs.".into(),
            category: "agent".into(),
            version: "0.3.1".into(),
            publisher: "Aurora Labs".into(),
            verified: true,
            installed: true,
            capabilities: vec![Capability::Agent, Capability::Tool],
            keywords: vec!["git".into(), "commit".into(), "提交".into(), "代码".into(), "dev".into()],
            icon_gradient: ["#A7C9B8".into(), "#0F2847".into()],
        },
        Plugin {
            id: "com.aurora.research-briefer".into(),
            name: "研究简报".into(),
            name_en: "Research Briefer".into(),
            description: "把长篇调研报告压缩成 5 分钟可读完的简报，保留关键引用。".into(),
            description_en: "Compresses long research reports into a 5-minute brief with key citations preserved.".into(),
            category: "agent".into(),
            version: "0.2.0".into(),
            publisher: "Aurora Labs".into(),
            verified: true,
            installed: false,
            capabilities: vec![Capability::Agent],
            keywords: vec!["research".into(), "调研".into(), "summary".into(), "摘要".into(), "doc".into()],
            icon_gradient: ["#F4EFE7".into(), "#A7C9B8".into()],
        },
        Plugin {
            id: "com.aurora.calendar-helper".into(),
            name: "日程助手".into(),
            name_en: "Calendar Helper".into(),
            description: "从邮件和聊天里提取时间约定，自动写入日历。".into(),
            description_en: "Extracts time commitments from email and chat and writes them to your calendar.".into(),
            category: "tool".into(),
            version: "1.0.4".into(),
            publisher: "Aurora Labs".into(),
            verified: true,
            installed: false,
            capabilities: vec![Capability::Tool, Capability::Network],
            keywords: vec!["calendar".into(), "日历".into(), "schedule".into(), "日程".into(), "email".into()],
            icon_gradient: ["#0F2847".into(), "#A7C9B8".into()],
        },
        Plugin {
            id: "com.aurora.image-curator".into(),
            name: "图像策展".into(),
            name_en: "Image Curator".into(),
            description: "为文件夹里的图片自动生成标题、alt 文本和关键词。".into(),
            description_en: "Generates titles, alt text, and keywords for images in a folder.".into(),
            category: "tool".into(),
            version: "0.4.2".into(),
            publisher: "Aurora Labs".into(),
            verified: true,
            installed: false,
            capabilities: vec![Capability::Tool, Capability::Filesystem],
            keywords: vec!["image".into(), "图像".into(), "alt".into(), "metadata".into(), "photo".into()],
            icon_gradient: ["#A7C9B8".into(), "#1F3A57".into()],
        },
        Plugin {
            id: "com.deepseek.codellm-local".into(),
            name: "本地代码模型".into(),
            name_en: "Local Code Model".into(),
            description: "把 7B 量化模型跑在本地，零调用费用回答代码问题。".into(),
            description_en: "Runs a 7B quantized model locally for zero-cost code Q&A.".into(),
            category: "model-provider".into(),
            version: "0.1.0".into(),
            publisher: "DeepSeek".into(),
            verified: true,
            installed: false,
            capabilities: vec![Capability::ModelProvider],
            keywords: vec!["llm".into(), "local".into(), "本地".into(), "模型".into(), "code".into()],
            icon_gradient: ["#0F2847".into(), "#F4EFE7".into()],
        },
        Plugin {
            id: "com.aurora.workflow-engine".into(),
            name: "工作流引擎".into(),
            name_en: "Workflow Engine".into(),
            description: "把多个 plugin 串成可重放的 pipeline，适合每周固定流程。".into(),
            description_en: "Chains multiple plugins into a replayable pipeline for recurring weekly flows.".into(),
            category: "skill".into(),
            version: "0.5.0".into(),
            publisher: "Aurora Labs".into(),
            verified: true,
            installed: false,
            capabilities: vec![Capability::Skill, Capability::Agent],
            keywords: vec!["workflow".into(), "工作流".into(), "pipeline".into(), "automation".into(), "自动化".into()],
            icon_gradient: ["#F4EFE7".into(), "#0F2847".into()],
        },
        Plugin {
            id: "com.aurora.translator".into(),
            name: "双向翻译".into(),
            name_en: "Bidirectional Translator".into(),
            description: "中英双向翻译，保持术语一致性与代码不译。".into(),
            description_en: "Bilingual ZH↔EN translation with term consistency and code preservation.".into(),
            category: "tool".into(),
            version: "2.1.0".into(),
            publisher: "Aurora Labs".into(),
            verified: true,
            installed: true,
            capabilities: vec![Capability::Tool],
            keywords: vec!["translate".into(), "翻译".into(), "i18n".into(), "bilingual".into(), "双语".into()],
            icon_gradient: ["#A7C9B8".into(), "#0F2847".into()],
        },
        Plugin {
            id: "com.aurora.subagent-coordinator".into(),
            name: "子代理协调".into(),
            name_en: "Subagent Coordinator".into(),
            description: "把大型任务拆给多个子代理并行执行，结果汇总。".into(),
            description_en: "Splits large tasks across parallel subagents and merges results.".into(),
            category: "agent".into(),
            version: "0.2.3".into(),
            publisher: "Aurora Labs".into(),
            verified: true,
            installed: false,
            capabilities: vec![Capability::Agent, Capability::Subprocess],
            keywords: vec!["subagent".into(), "子代理".into(), "parallel".into(), "并行".into(), "task".into()],
            icon_gradient: ["#1F3A57".into(), "#A7C9B8".into()],
        },
    ]
}

// ── catalog assembly ──────────────────────────────────────────────────

fn load_merged(app: &tauri::AppHandle) -> Vec<Plugin> {
    let dir = match app.path().app_data_dir() {
        Ok(d) => d,
        Err(e) => {
            log::warn!("app_data_dir: {e}");
            return mock_catalog();
        }
    };
    let (catalog, _source) = awesome_catalog::load_or_fetch(&dir, false);
    if catalog.entries.is_empty() {
        return mock_catalog();
    }
    catalog.entries.iter().map(entry_to_plugin).collect()
}

fn entry_to_plugin(entry: &AwesomeEntry) -> Plugin {
    let capabilities = capabilities_for_category(&entry.category);
    let keywords = derive_keywords(entry);
    Plugin {
        id: entry.id.clone(),
        name: entry.name.clone(),
        name_en: entry.name.clone(),
        description: entry.description.clone(),
        description_en: entry.description.clone(),
        category: entry.category.clone(),
        version: "latest".into(),
        publisher: entry
            .id
            .split('/')
            .next()
            .unwrap_or(&entry.id)
            .to_string(),
        verified: true,
        installed: false,
        capabilities,
        keywords,
        icon_gradient: gradient_for_category(&entry.category),
    }
}

fn capabilities_for_category(cat: &str) -> Vec<Capability> {
    match cat {
        "ui" | "usage" | "theme" | "market" => vec![Capability::Client],
        "model" => vec![Capability::ModelProvider],
        "session" | "memory" => vec![Capability::Host],
        "skill" => vec![Capability::Skill],
        "workflow" => vec![Capability::Agent],
        "git" => vec![Capability::Tool, Capability::Filesystem, Capability::Subprocess],
        "remote" => vec![Capability::Network, Capability::Client],
        // tools / browser / vision / voice / docs / notify / dev / security / fun
        _ => vec![Capability::Tool],
    }
}

fn gradient_for_category(cat: &str) -> [String; 2] {
    match cat {
        "ui" | "theme" => ["#F4EFE7".into(), "#A7C9B8".into()],
        "tools" | "browser" => ["#0F2847".into(), "#A7C9B8".into()],
        "git" => ["#A7C9B8".into(), "#0F2847".into()],
        "model" => ["#0F2847".into(), "#F4EFE7".into()],
        "session" | "memory" => ["#1F3A57".into(), "#A7C9B8".into()],
        "skill" | "voice" | "vision" => ["#A7C9B8".into(), "#1F3A57".into()],
        "workflow" | "docs" => ["#F4EFE7".into(), "#0F2847".into()],
        _ => ["#A7C9B8".into(), "#0F2847".into()],
    }
}

fn derive_keywords(entry: &AwesomeEntry) -> Vec<String> {
    let mut tokens: Vec<String> = entry
        .id
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
        .collect();
    for token in entry.description.split_whitespace() {
        let t = token
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if t.len() >= 3 && !tokens.iter().any(|x| x == &t) {
            tokens.push(t);
        }
    }
    if !tokens.iter().any(|x| x == &entry.category) {
        tokens.push(entry.category.clone());
    }
    tokens.truncate(16);
    tokens
}

fn is_mock_id(id: &str) -> bool {
    id.starts_with("com.aurora.") || id.starts_with("com.deepseek.")
}

// ── profile resolution ───────────────────────────────────────────────

/// Resolve the DeepSeek Harness home directory. Honors `$DSH_HOME` if set,
/// otherwise falls back to `~/.dsh` (matches `@deepseek-ai/dsh-home-paths`).
fn dsh_home_dir() -> PathBuf {
    if let Ok(value) = std::env::var("DSH_HOME") {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".dsh");
    }
    PathBuf::from(".dsh")
}

/// Pick the dsh profile we install plugins into. The user's running
/// harness is the `web` profile (we spawn `dsh web` at startup), so that's
/// the natural target. Falls back to the first profile directory present,
/// then to `web` if the directory exists.
fn pick_install_profile(_app: &tauri::AppHandle) -> Option<String> {
    pick_profile_from(&dsh_home_dir())
}

fn pick_profile_from(home: &std::path::Path) -> Option<String> {
    let profiles = home.join("profiles");
    if !profiles.is_dir() {
        return None;
    }
    let mut entries: Vec<String> = std::fs::read_dir(&profiles)
        .ok()?
        .filter_map(|entry| {
            let e = entry.ok()?;
            let path = e.path();
            if path.is_dir() {
                e.file_name().to_str().map(String::from)
            } else {
                None
            }
        })
        .collect();
    if entries.is_empty() {
        return None;
    }
    if entries.iter().any(|n| n == "web") {
        return Some("web".into());
    }
    // read_dir order is platform/filesystem-dependent — sort so the fallback
    // is deterministic across Windows (NTFS) and macOS/Linux.
    entries.sort();
    Some(entries.into_iter().next().unwrap())
}

/// Return the sorted list of profile directory names under
/// `$DSH_HOME/profiles/` (or `~/.dsh/profiles/`).
fn list_profiles_from(home: &std::path::Path) -> Vec<String> {
    let profiles = home.join("profiles");
    let mut names: Vec<String> = std::fs::read_dir(&profiles)
        .map(|iter| {
            iter.filter_map(|entry| {
                let e = entry.ok()?;
                let path = e.path();
                if path.is_dir() {
                    e.file_name().to_str().map(String::from)
                } else {
                    None
                }
            })
            .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

// ── scoring (testable, no AppHandle) ──────────────────────────────────

fn score_recommendations(catalog: &[Plugin], query: &str, limit: usize) -> Vec<Plugin> {
    let tokens: Vec<String> = query
        .to_lowercase()
        .split_whitespace()
        .map(|s| s.trim_matches(|c: char| !c.is_alphanumeric()).to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if tokens.is_empty() {
        return catalog.iter().take(limit).cloned().collect();
    }

    let mut scored: Vec<(usize, Plugin)> = catalog
        .iter()
        .cloned()
        .map(|p| {
            let mut hay = String::new();
            hay.push_str(&p.name);
            hay.push(' ');
            hay.push_str(&p.name_en);
            hay.push(' ');
            hay.push_str(&p.description);
            hay.push(' ');
            hay.push_str(&p.description_en);
            hay.push(' ');
            hay.push_str(&p.category);
            hay.push(' ');
            hay.push_str(&p.keywords.join(" "));
            let hay = hay.to_lowercase();
            let score = tokens.iter().filter(|t| hay.contains(t.as_str())).count();
            (score, p)
        })
        .filter(|(s, _)| *s > 0)
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
    scored.into_iter().take(limit).map(|(_, p)| p).collect()
}

// ── tauri commands ────────────────────────────────────────────────────

#[tauri::command]
pub fn list_plugins(app: tauri::AppHandle) -> Vec<Plugin> {
    load_merged(&app)
}

#[tauri::command]
pub fn get_plugin_detail(app: tauri::AppHandle, id: String) -> Result<PluginDetail, String> {
    load_merged(&app)
        .into_iter()
        .find(|p| p.id == id)
        .map(|p| PluginDetail {
            summary: p,
            changelog: "来自 awesome-dsh-plugin 的精选插件 — 查看 GitHub 仓库获取最新版本与更新日志。".into(),
            permissions: vec!["按需声明（请阅读仓库 README 中的 dsh.bundle 清单）".into()],
            risk_level: "medium".into(),
            risk_summary: "该插件来自社区，请在安装前查看其源码与作者背景。".into(),
            downloaded: 0,
        })
        .ok_or_else(|| format!("plugin not found: {id}"))
}

#[tauri::command]
pub fn recommend_plugins(app: tauri::AppHandle, query: String, limit: usize) -> Vec<Plugin> {
    let catalog = load_merged(&app);
    score_recommendations(&catalog, &query, limit)
}

#[tauri::command]
pub fn refresh_catalog(app: tauri::AppHandle) -> Result<RefreshResult, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let (catalog, source) = awesome_catalog::load_or_fetch(&dir, true);
    Ok(RefreshResult {
        entry_count: catalog.entries.len(),
        source: source_label(source).into(),
        generated_at_ms: catalog.generated_at_ms,
    })
}

#[tauri::command]
pub fn catalog_status(app: tauri::AppHandle) -> Result<RefreshResult, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let (catalog, source) = awesome_catalog::load_cache_for_dir(&dir);
    Ok(RefreshResult {
        entry_count: catalog.entries.len(),
        source: source_label(source).into(),
        generated_at_ms: catalog.generated_at_ms,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileInfo {
    pub home: String,
    pub active: Option<String>,
    pub available: Vec<String>,
}

#[tauri::command]
pub fn dsh_profile_info() -> ProfileInfo {
    let home = dsh_home_dir();
    ProfileInfo {
        home: home.display().to_string(),
        active: pick_profile_from(&home),
        available: list_profiles_from(&home),
    }
}

fn source_label(s: awesome_catalog::CatalogSource) -> &'static str {
    match s {
        awesome_catalog::CatalogSource::Fresh => "fresh",
        awesome_catalog::CatalogSource::Cached => "cached",
        awesome_catalog::CatalogSource::StaleCache => "stale-cache",
        awesome_catalog::CatalogSource::Empty => "empty",
    }
}

#[tauri::command]
pub async fn install_plugin(
    app: tauri::AppHandle,
    id: String,
    version: String,
) -> Result<InstallResult, String> {
    if is_mock_id(&id) {
        log::info!("install requested (mock entry): {id}@{version}");
        return Ok(InstallResult {
            plugin_id: id,
            version,
            status: "success".into(),
            message: "已记录安装请求（mock 条目，无对应 dsh 插件）。".into(),
        });
    }
    let url = lookup_url(&app, &id).ok_or_else(|| format!("plugin url not found: {id}"))?;
    let profile = pick_install_profile(&app).ok_or_else(|| {
        "未找到 dsh profile：请先运行 `dsh web` 初始化 ~/.dsh/profiles/web/".to_string()
    })?;
    let invocation = run_dsh(
        &app,
        &["plugin", "--profile", &profile, "add", &url],
    )
    .await?;
    Ok(invocation_to_result(invocation, &id, &version, "add"))
}

#[tauri::command]
pub async fn uninstall_plugin(
    app: tauri::AppHandle,
    id: String,
) -> Result<InstallResult, String> {
    if is_mock_id(&id) {
        log::info!("uninstall requested (mock entry): {id}");
        return Ok(InstallResult {
            plugin_id: id,
            version: "current".into(),
            status: "success".into(),
            message: "已记录卸载请求（mock 条目）。".into(),
        });
    }
    let profile = pick_install_profile(&app).ok_or_else(|| {
        "未找到 dsh profile：请先运行 `dsh web` 初始化 ~/.dsh/profiles/web/".to_string()
    })?;
    let invocation = run_dsh(
        &app,
        &["plugin", "--profile", &profile, "remove", &id],
    )
    .await?;
    Ok(invocation_to_result(invocation, &id, "current", "remove"))
}

fn lookup_url(app: &tauri::AppHandle, id: &str) -> Option<String> {
    let dir = app.path().app_data_dir().ok()?;
    let (catalog, _source) = awesome_catalog::load_or_fetch(&dir, false);
    catalog
        .entries
        .iter()
        .find(|e| e.id == id)
        .map(|e| e.url.clone())
}

async fn run_dsh(app: &tauri::AppHandle, args: &[&str]) -> Result<DshInvocation, String> {
    let sidecar = app.shell().sidecar("dsh").map_err(|e| format!("dsh sidecar: {e}"))?;
    let (mut rx, _child) = sidecar
        .args(args)
        .spawn()
        .map_err(|e| format!("spawn dsh {}: {e}", args.join(" ")))?;

    let mut stdout = String::new();
    let mut stderr = String::new();
    let mut exit_code: Option<i32> = None;

    while let Some(event) = rx.recv().await {
        match event {
            ShellEvent::Stdout(bytes) => stdout.push_str(&String::from_utf8_lossy(&bytes)),
            ShellEvent::Stderr(bytes) => stderr.push_str(&String::from_utf8_lossy(&bytes)),
            ShellEvent::Terminated(payload) => {
                exit_code = payload.code;
                break;
            }
            ShellEvent::Error(e) => {
                stderr.push_str(&e);
                break;
            }
            _ => {}
        }
    }

    Ok(DshInvocation {
        exit_code,
        stdout,
        stderr,
    })
}

fn invocation_to_result(
    inv: DshInvocation,
    plugin_id: &str,
    version: &str,
    verb: &str,
) -> InstallResult {
    let success = inv.exit_code == Some(0);
    let status = if success { "success" } else { "failed" }.to_string();
    let message = if success {
        let trimmed = inv.stdout.trim();
        if trimmed.is_empty() {
            format!("dsh plugin {verb} 完成")
        } else {
            trimmed.to_string()
        }
    } else {
        let trimmed = inv.stderr.trim();
        if trimmed.is_empty() {
            format!("dsh plugin {verb} 失败（退出码 {:?}）", inv.exit_code)
        } else {
            trimmed.to_string()
        }
    };
    InstallResult {
        plugin_id: plugin_id.to_string(),
        version: version.to_string(),
        status,
        message,
    }
}

// ── tests ─────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_catalog_has_eight() {
        assert_eq!(mock_catalog().len(), 8);
    }

    #[test]
    fn entry_to_plugin_maps_fields() {
        let entry = AwesomeEntry {
            id: "owner/dsh-x".into(),
            name: "owner/dsh-x".into(),
            url: "https://github.com/owner/dsh-x".into(),
            category: "git".into(),
            category_label: "Git & Code Review".into(),
            description: "A review helper.".into(),
        };
        let p = entry_to_plugin(&entry);
        assert_eq!(p.id, "owner/dsh-x");
        assert_eq!(p.publisher, "owner");
        assert!(p.verified);
        assert!(!p.installed);
        assert_eq!(p.version, "latest");
        assert!(p.capabilities.contains(&Capability::Tool));
        assert!(p.capabilities.contains(&Capability::Filesystem));
        assert!(p.keywords.contains(&"git".to_string()));
    }

    #[test]
    fn category_capability_table_is_exhaustive() {
        // Every category the parser emits must have an entry in the table.
        for cat in [
            "ui", "usage", "theme", "model", "session", "memory", "tools", "browser",
            "vision", "voice", "docs", "skill", "workflow", "git", "notify", "dev",
            "security", "remote", "market", "fun",
        ] {
            assert!(
                !capabilities_for_category(cat).is_empty(),
                "missing capabilities for category {cat}"
            );
        }
    }

    #[test]
    fn recommend_picks_keyword_match() {
        let catalog = mock_catalog();
        let r = score_recommendations(&catalog, "git commit 提交", 3);
        assert!(!r.is_empty());
        assert_eq!(r[0].id, "com.aurora.git-commit-writer");
    }

    #[test]
    fn recommend_empty_query_returns_top() {
        let catalog = mock_catalog();
        let r = score_recommendations(&catalog, "", 4);
        assert_eq!(r.len(), 4);
    }

    #[test]
    fn mock_id_detector() {
        assert!(is_mock_id("com.aurora.foo"));
        assert!(is_mock_id("com.deepseek.bar"));
        assert!(!is_mock_id("01Virex/dsh-status-rotator"));
        assert!(!is_mock_id("owner/repo#subname"));
    }

    #[test]
    fn profile_picker_prefers_web() {
        let home = tempdir("aurora-pick-prefers");
        let profiles = home.join("profiles");
        std::fs::create_dir_all(profiles.join("headless")).unwrap();
        std::fs::create_dir_all(profiles.join("web")).unwrap();
        std::fs::create_dir_all(profiles.join("tui")).unwrap();
        assert_eq!(pick_profile_from(&home).as_deref(), Some("web"));
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn profile_picker_falls_back_to_first() {
        let home = tempdir("aurora-pick-fallback");
        let profiles = home.join("profiles");
        std::fs::create_dir_all(profiles.join("tui")).unwrap();
        std::fs::create_dir_all(profiles.join("headless")).unwrap();
        // After the deterministic-sort fix, fallback picks the first entry
        // alphabetically ("headless" < "tui"), not the first on disk.
        assert_eq!(pick_profile_from(&home).as_deref(), Some("headless"));
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn profile_picker_returns_none_when_missing() {
        let home = tempdir("aurora-pick-empty");
        assert!(pick_profile_from(&home).is_none());
        assert!(list_profiles_from(&home).is_empty());
        let _ = std::fs::remove_dir_all(home);
    }

    fn tempdir(label: &str) -> std::path::PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("{label}-{}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        p
    }
}