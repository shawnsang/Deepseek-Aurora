//! Plugin description translation — locale-driven, cache-first.
//!
//! Source text is always English (awesome-dsh-plugin README). The user picks
//! a target locale in `PluginCenter` (auto-detected from
//! `navigator.language`, with a dropdown override). Translations are
//! produced via `dsh --profile headless "<prompt>"` — that profile uses
//! the user's harness-configured model + DEEPSEEK_API_KEY, so Aurora does
//! not need to know which model or endpoint to call.
//!
//! Cache layout (`<app_data_dir>/plugin-center/translations-v1.json`):
//! ```text
//! {
//!   "locale": "zh-CN",
//!   "source_etag": "<etag from awesome catalog>",
//!   "entries": {
//!     "owner/dsh-x": { "name": "...", "description": "...", "updated_at_ms": 1700000000000 }
//!   }
//! }
//! ```
//!
//! The cache is invalidated wholesale when the awesome catalog ETag
//! changes — the source texts are different, so previous translations
//! don't apply. (We could be more granular per-id, but the upstream
//! catalog rarely churns individual entries, and a full retranslate on
//! ETag change keeps the cache trivially correct.)

use crate::awesome_catalog::{self, AwesomeCatalog};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CACHE_FILENAME: &str = "translations-v1.json";
const CACHE_SUBDIR: &str = "plugin-center";
const DSH_TIMEOUT: Duration = Duration::from_secs(45);
/// Soft cap on input length — keeps prompts below typical model context
/// windows even for chunky descriptions.
const MAX_INPUT_CHARS: usize = 400;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationEntry {
    pub name: String,
    pub description: String,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TranslationCache {
    pub locale: String,
    pub source_etag: Option<String>,
    pub entries: BTreeMap<String, TranslationEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationView {
    pub id: String,
    pub locale: String,
    pub name: Option<String>,
    pub description: Option<String>,
    /// `true` when an entry exists in the cache for this id+locale.
    pub cached: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateRequest {
    pub id: String,
    pub locale: String,
    pub source_etag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateResult {
    pub id: String,
    pub locale: String,
    pub status: String,
    pub message: String,
    pub entry: Option<TranslationEntry>,
}

// ── cache I/O ─────────────────────────────────────────────────────────

pub fn cache_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(CACHE_SUBDIR).join(CACHE_FILENAME)
}

pub fn load_cache(app_data_dir: &Path) -> TranslationCache {
    let raw = match fs::read_to_string(cache_path(app_data_dir)) {
        Ok(r) => r,
        Err(_) => return TranslationCache::default(),
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_cache(app_data_dir: &Path, cache: &TranslationCache) -> Result<(), String> {
    let path = cache_path(app_data_dir);
    let parent = path
        .parent()
        .ok_or_else(|| format!("cache path has no parent: {}", path.display()))?;
    fs::create_dir_all(parent).map_err(|e| format!("mkdir cache: {e}"))?;
    let tmp = parent.join(format!("{}.{}.tmp", CACHE_FILENAME, std::process::id()));
    let json = serde_json::to_string_pretty(cache).map_err(|e| format!("serialize cache: {e}"))?;
    {
        let mut f = fs::File::create(&tmp).map_err(|e| format!("create tmp: {e}"))?;
        f.write_all(json.as_bytes()).map_err(|e| format!("write tmp: {e}"))?;
        f.sync_all().ok();
    }
    fs::rename(&tmp, &path).map_err(|e| format!("rename cache: {e}"))
}

/// Drop the entire cache if the awesome catalog ETag changed since we
/// last translated. Called before serving entries so the UI never sees
/// stale translations against fresh source text.
pub fn invalidate_on_etag_change(cache: &mut TranslationCache, catalog: &AwesomeCatalog) {
    if cache.source_etag != catalog.source_etag {
        cache.entries.clear();
        cache.source_etag = catalog.source_etag.clone();
        cache.locale.clear();
    }
}

// ── locale helpers ────────────────────────────────────────────────────

/// The locales we surface in the UI dropdown. Order matters — first is
/// the default fallback when `navigator.language` doesn't match.
pub const SUPPORTED_LOCALES: &[(&str, &str)] = &[
    ("en", "English"),
    ("zh-CN", "简体中文"),
    ("zh-TW", "繁體中文"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("es", "Español"),
];

/// Map `navigator.language`-style strings to our supported set. Falls
/// back to the closest supported prefix, then to `"en"`.
pub fn normalize_locale(raw: &str) -> &'static str {
    if raw.is_empty() {
        return "en";
    }
    let lower = raw.to_ascii_lowercase();
    if let Some((code, _)) = SUPPORTED_LOCALES.iter().find(|(c, _)| c.eq_ignore_ascii_case(&lower)) {
        return code;
    }
    // Strip region (`zh-CN` → `zh`) and try the family.
    let family = lower.split(['-', '_']).next().unwrap_or(&lower);
    if let Some((code, _)) = SUPPORTED_LOCALES.iter().find(|(c, _)| c.eq_ignore_ascii_case(family)) {
        return code;
    }
    if family == "zh" {
        return "zh-CN";
    }
    "en"
}

fn locale_label(code: &str) -> &'static str {
    SUPPORTED_LOCALES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, label)| *label)
        .unwrap_or("en")
}

// ── dsh headless invocation ───────────────────────────────────────────

/// Build the prompt sent to `dsh --profile headless`. We deliberately
/// keep the format terse so the model doesn't waste tokens on scaffolding.
fn build_prompt(name_en: &str, description_en: &str, locale: &str) -> String {
    let desc = truncate(description_en, MAX_INPUT_CHARS);
    format!(
        "Translate the following plugin name and one-line description into {lang}. \
Return a JSON object with exactly two keys: `name` and `description`. \
Keep the name short (≤ 32 characters). Preserve technical terms, repo paths, and code snippets verbatim. \
Do not add commentary.\n\n\
Name: {name}\nDescription: {desc}\n\n\
JSON:",
        lang = locale_label(locale),
        name = name_en,
        desc = desc,
    )
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max).collect();
    out.push('…');
    out
}

#[derive(Debug, serde::Deserialize)]
struct ParsedTranslation {
    name: String,
    description: String,
}

/// Parse the JSON object from the model output. Tolerant of surrounding
/// prose (the model often wraps the JSON in backticks).
fn parse_model_json(text: &str) -> Option<ParsedTranslation> {
    // First try the whole text as JSON.
    if let Ok(p) = serde_json::from_str::<ParsedTranslation>(text.trim()) {
        return Some(p);
    }
    // Else look for the first {...} block.
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str::<ParsedTranslation>(&text[start..=end]).ok()
}

fn run_headless(prompt: &str) -> Result<String, String> {
    // Reuse the dsh sidecar binary that Tauri's bundle already stages.
    // The Rust crate sees the same `dsh-<triple>` symlink via the
    // PATH it inherits — `dsh` resolves through the shell-side launch
    // script `scripts/stage-dsh-sidecar.sh`.
    let mut child = Command::new("dsh")
        .args(["--profile", "headless", prompt])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn dsh headless: {e}"))?;
    let start = SystemTime::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut out = String::new();
                if let Some(mut s) = child.stdout.take() {
                    let _ = std::io::Read::read_to_string(&mut s, &mut out);
                }
                if !status.success() {
                    let mut err = String::new();
                    if let Some(mut s) = child.stderr.take() {
                        let _ = std::io::Read::read_to_string(&mut s, &mut err);
                    }
                    return Err(if err.is_empty() {
                        format!("dsh exited with status {status}")
                    } else {
                        err.trim().to_string()
                    });
                }
                return Ok(out);
            }
            Ok(None) => {
                if start.elapsed().unwrap_or_default() > DSH_TIMEOUT {
                    let _ = child.kill();
                    return Err("dsh headless timed out".into());
                }
                std::thread::sleep(Duration::from_millis(80));
            }
            Err(e) => return Err(format!("wait dsh: {e}")),
        }
    }
}

// ── public translation flow ──────────────────────────────────────────

pub fn ensure_locale(cache: &mut TranslationCache, locale: &str) {
    if cache.locale != locale {
        cache.entries.clear();
        cache.locale = locale.to_string();
    }
}

fn load_catalog(app_data_dir: &Path) -> AwesomeCatalog {
    let (catalog, _source) = awesome_catalog::load_or_fetch(app_data_dir, false);
    catalog
}

/// Build the `TranslationView`s for a list of plugin ids. Entries missing
/// from the cache return `cached: false` and `name: None` — the UI falls
/// back to the English source text.
pub fn views_for(app_data_dir: &Path, locale: &str, ids: &[String]) -> Vec<TranslationView> {
    let mut cache = load_cache(app_data_dir);
    let catalog = load_catalog(app_data_dir);
    invalidate_on_etag_change(&mut cache, &catalog);
    ensure_locale(&mut cache, locale);
    let _ = save_cache(app_data_dir, &cache);

    ids.iter()
        .map(|id| {
            let entry = cache.entries.get(id);
            TranslationView {
                id: id.clone(),
                locale: locale.to_string(),
                name: entry.map(|e| e.name.clone()),
                description: entry.map(|e| e.description.clone()),
                cached: entry.is_some(),
            }
        })
        .collect()
}

/// Translate a single plugin and persist. Returns the new entry, or an
/// error if `dsh --profile headless` failed. Already-translated entries
/// (matching ETag) are returned without re-running the model.
pub fn translate_one(app_data_dir: &Path, req: &TranslateRequest) -> TranslateResult {
    let mut cache = load_cache(app_data_dir);
    let catalog = load_catalog(app_data_dir);
    invalidate_on_etag_change(&mut cache, &catalog);
    ensure_locale(&mut cache, &req.locale);

    if let Some(entry) = cache.entries.get(&req.id) {
        return TranslateResult {
            id: req.id.clone(),
            locale: req.locale.clone(),
            status: "cached".into(),
            message: "已是最新".into(),
            entry: Some(entry.clone()),
        };
    }

    let Some(source) = catalog.entries.iter().find(|e| e.id == req.id) else {
        return TranslateResult {
            id: req.id.clone(),
            locale: req.locale.clone(),
            status: "missing".into(),
            message: format!("plugin not in catalog: {}", req.id),
            entry: None,
        };
    };

    let prompt = build_prompt(&source.name, &source.description, &req.locale);
    let raw = match run_headless(&prompt) {
        Ok(s) => s,
        Err(e) => {
            return TranslateResult {
                id: req.id.clone(),
                locale: req.locale.clone(),
                status: "failed".into(),
                message: e,
                entry: None,
            }
        }
    };

    let parsed = match parse_model_json(&raw) {
        Some(p) => p,
        None => {
            return TranslateResult {
                id: req.id.clone(),
                locale: req.locale.clone(),
                status: "parse-error".into(),
                message: format!("无法解析模型输出: {}", truncate(&raw, 120)),
                entry: None,
            }
        }
    };

    let entry = TranslationEntry {
        name: parsed.name.trim().to_string(),
        description: parsed.description.trim().to_string(),
        updated_at_ms: now_ms(),
    };
    cache.entries.insert(req.id.clone(), entry.clone());
    if let Err(e) = save_cache(app_data_dir, &cache) {
        return TranslateResult {
            id: req.id.clone(),
            locale: req.locale.clone(),
            status: "save-error".into(),
            message: e,
            entry: Some(entry),
        };
    }
    TranslateResult {
        id: req.id.clone(),
        locale: req.locale.clone(),
        status: "translated".into(),
        message: "ok".into(),
        entry: Some(entry),
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

// ── tauri commands ────────────────────────────────────────────────────

use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocaleInfo {
    pub code: &'static str,
    pub label: &'static str,
}

#[tauri::command]
pub fn supported_locales() -> Vec<LocaleInfo> {
    SUPPORTED_LOCALES
        .iter()
        .map(|(code, label)| LocaleInfo { code, label: *label })
        .collect()
}

#[tauri::command]
pub fn normalize_locale_cmd(raw: String) -> String {
    normalize_locale(&raw).to_string()
}

#[tauri::command]
pub fn list_translations(
    app: tauri::AppHandle,
    locale: String,
    ids: Vec<String>,
) -> Result<Vec<TranslationView>, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("app_data_dir: {e}"))?;
    Ok(views_for(&dir, &normalize_locale(&locale), &ids))
}

#[tauri::command]
pub fn translate_plugin(
    app: tauri::AppHandle,
    id: String,
    locale: String,
    source_etag: Option<String>,
) -> Result<TranslateResult, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("app_data_dir: {e}"))?;
    Ok(translate_one(
        &dir,
        &TranslateRequest {
            id,
            locale: normalize_locale(&locale).to_string(),
            source_etag,
        },
    ))
}

// ── tests ─────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_locale_matches_supported() {
        assert_eq!(normalize_locale("zh-CN"), "zh-CN");
        assert_eq!(normalize_locale("zh"), "zh-CN");
        assert_eq!(normalize_locale("zh-HK"), "zh-CN");
        assert_eq!(normalize_locale("en-US"), "en");
        assert_eq!(normalize_locale("ja-JP"), "ja");
        assert_eq!(normalize_locale(""), "en");
        assert_eq!(normalize_locale("xx"), "en");
    }

    #[test]
    fn parse_model_json_handles_prose_wrapping() {
        let raw = "Here is the translation:\n```json\n{\"name\":\"翻译\",\"description\":\"测试\"}\n```";
        let p = parse_model_json(raw).unwrap();
        assert_eq!(p.name, "翻译");
        assert_eq!(p.description, "测试");
    }

    #[test]
    fn parse_model_json_handles_plain() {
        let p = parse_model_json("{\"name\":\"x\",\"description\":\"y\"}").unwrap();
        assert_eq!(p.name, "x");
        assert_eq!(p.description, "y");
    }

    #[test]
    fn truncate_caps_by_chars() {
        let s = "a".repeat(500);
        assert_eq!(truncate(&s, MAX_INPUT_CHARS).chars().count(), MAX_INPUT_CHARS + 1);
        assert_eq!(truncate("short", MAX_INPUT_CHARS), "short");
    }

    #[test]
    fn build_prompt_includes_locale_and_text() {
        let p = build_prompt("owner/x", "Does X.", "zh-CN");
        assert!(p.contains("简体中文"));
        assert!(p.contains("owner/x"));
        assert!(p.contains("Does X."));
    }

    #[test]
    fn views_for_returns_cached_false_when_empty() {
        let dir = tempdir();
        let catalog = load_catalog(&dir);
        if !catalog.entries.is_empty() {
            let id = catalog.entries[0].id.clone();
            let views = views_for(&dir, "zh-CN", &[id.clone()]);
            assert_eq!(views[0].id, id);
            assert!(!views[0].cached);
        }
    }

    fn tempdir() -> std::path::PathBuf {
        let mut p = std::env::temp_dir();
        let stamp = now_ms();
        p.push(format!("aurora-translation-test-{stamp}"));
        std::fs::create_dir_all(&p).unwrap();
        p
    }
}