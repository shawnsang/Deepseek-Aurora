//! Awesome DSH Plugin catalog — fetch + parse + cache.
//!
//! Source: <https://github.com/awesome-dsh-plugin/awesome-dsh-plugin>.
//! The data is curated (every entry is verified installable via
//! `dsh plugin add`), bilingual (en/zh), and structured: the README is
//! generated from `data/plugins/<owner>__<repo>.yml` files, and our
//! parser walks the rendered markdown to recover the entries.
//!
//! Lifecycle:
//!   1. On first call after startup, `load_or_fetch()` reads the cached
//!      snapshot from `<app_data_dir>/plugin-center/awesome-catalog-v1.json`.
//!      If the snapshot's `generated_at_ms` is older than 24 h, or if the
//!      caller explicitly requested a refresh, we re-fetch the README.
//!   2. Fetch is HTTPS-only with `If-None-Match: <etag>`, 5 s timeout,
//!      2 MiB body cap. On `304 Not Modified` we keep the cached snapshot.
//!   3. On `200 OK` we parse the markdown, then atomically rename-write
//!      the new snapshot to the cache file.
//!   4. On any error (network, parse, schema) we keep the cached snapshot
//!      if available; if no cache exists either, the renderer falls back
//!      to the bundled mock catalog and surfaces an "offline" banner.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const README_URL_EN: &str = "https://cdn.jsdelivr.net/gh/awesome-dsh-plugin/awesome-dsh-plugin@main/README.md";
const CACHE_FILENAME: &str = "awesome-catalog-v1.json";
const CACHE_SUBDIR: &str = "plugin-center";
const MAX_AGE_MS: i64 = 24 * 60 * 60 * 1000;
const FETCH_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AwesomeEntry {
    /// Stable identifier — the link text from the awesome list, e.g.
    /// `"01Virex/dsh-status-rotator"` or `"owner/repo#subname"` for
    /// monorepo subpackages.
    pub id: String,
    pub name: String,
    pub url: String,
    /// Slug from the awesome-list category enum (e.g. `"ui"`, `"git"`).
    pub category: String,
    /// Human-readable category label from the README section header
    /// (e.g. `"UI Enhancements"`).
    pub category_label: String,
    /// English one-line description.
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AwesomeCatalog {
    pub generated_at_ms: i64,
    pub source_etag: Option<String>,
    pub entries: Vec<AwesomeEntry>,
}

/// Outcome of `load_or_fetch` — tells the caller which strategy produced
/// the catalog so the UI can render a status banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogSource {
    /// Just-pulled snapshot from upstream README (HTTP 200 in `load_or_fetch`).
    Fresh,
    /// Cached snapshot still inside the 24 h window (no fetch needed).
    Cached,
    /// Cached snapshot used because the upstream call failed; user should
    /// see an "offline" hint.
    StaleCache,
    /// No cache and no network — caller falls back to mock catalog.
    Empty,
}

/// Pull a catalog snapshot, refreshing from upstream when the cached
/// snapshot is older than 24 h OR when `force_refresh` is set. All errors
/// are non-fatal: a missing cache plus a failed fetch yields
/// `CatalogSource::Empty`, and the renderer falls back to the bundled
/// mock catalog in that case.
pub fn load_or_fetch(
    app_data_dir: &Path,
    force_refresh: bool,
) -> (AwesomeCatalog, CatalogSource) {
    let path = cache_path(app_data_dir);
    let cached = load_cache(&path);

    if !force_refresh {
        if let Some(c) = cached.as_ref() {
            if now_ms() - c.generated_at_ms <= MAX_AGE_MS {
                return (c.clone(), CatalogSource::Cached);
            }
        }
    }

    let etag = cached.as_ref().and_then(|c| c.source_etag.clone());
    match fetch_remote(etag.as_deref()) {
        Ok(FetchOutcome::NotModified) => {
            let c = cached.unwrap_or_else(empty_catalog);
            (c.clone(), source_of(&c))
        }
        Ok(FetchOutcome::Updated {
            body,
            etag: new_etag,
        }) => match parse_readme(&body) {
            Ok(entries) => {
                let catalog = AwesomeCatalog {
                    generated_at_ms: now_ms(),
                    source_etag: new_etag,
                    entries,
                };
                let _ = save_cache(&path, &catalog);
                (catalog, CatalogSource::Fresh)
            }
            Err(e) => {
                log::warn!("awesome catalog parse failed: {e}");
                let c = cached.unwrap_or_else(empty_catalog);
                (c.clone(), source_of(&c))
            }
        },
        Err(e) => {
            log::warn!("awesome catalog fetch failed: {e}");
            let c = cached.unwrap_or_else(empty_catalog);
            (c.clone(), source_of(&c))
        }
    }
}

/// Read the cached catalog without making any network request. Used by
/// `catalog_status` so the UI can render "上次更新 X 分钟前" without
/// triggering a refresh.
pub fn load_cache_for_dir(
    app_data_dir: &Path,
) -> (AwesomeCatalog, CatalogSource) {
    let c = load_cache(&cache_path(app_data_dir)).unwrap_or_else(empty_catalog);
    let s = source_of(&c);
    (c, s)
}

/// Decide which `CatalogSource` to advertise for the given catalog, based
/// on staleness and entry count. Used by `load_cache_for_dir` and as the
/// fallback signal inside `load_or_fetch`.
pub fn source_of(catalog: &AwesomeCatalog) -> CatalogSource {
    if catalog.entries.is_empty() {
        return CatalogSource::Empty;
    }
    if now_ms() - catalog.generated_at_ms <= MAX_AGE_MS {
        CatalogSource::Cached
    } else {
        CatalogSource::StaleCache
    }
}

fn empty_catalog() -> AwesomeCatalog {
    AwesomeCatalog {
        generated_at_ms: 0,
        source_etag: None,
        entries: Vec::new(),
    }
}

fn cache_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(CACHE_SUBDIR).join(CACHE_FILENAME)
}

fn load_cache(path: &Path) -> Option<AwesomeCatalog> {
    let raw = fs::read_to_string(path).ok()?;
    match serde_json::from_str::<AwesomeCatalog>(&raw) {
        Ok(c) => Some(c),
        Err(e) => {
            log::warn!("awesome cache corrupt at {}: {e}", path.display());
            None
        }
    }
}

fn save_cache(path: &Path, catalog: &AwesomeCatalog) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("cache path has no parent: {}", path.display()))?;
    fs::create_dir_all(parent).map_err(|e| format!("mkdir cache: {e}"))?;
    let tmp = parent.join(format!(
        "{}.{}.tmp",
        CACHE_FILENAME,
        std::process::id()
    ));
    let json = serde_json::to_string_pretty(catalog)
        .map_err(|e| format!("serialize cache: {e}"))?;
    {
        let mut f = fs::File::create(&tmp)
            .map_err(|e| format!("create cache tmp: {e}"))?;
        f.write_all(json.as_bytes())
            .map_err(|e| format!("write cache tmp: {e}"))?;
        f.sync_all().ok();
    }
    fs::rename(&tmp, path).map_err(|e| format!("rename cache: {e}"))
}

enum FetchOutcome {
    NotModified,
    Updated {
        body: String,
        etag: Option<String>,
    },
}

fn fetch_remote(etag: Option<&str>) -> Result<FetchOutcome, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(FETCH_TIMEOUT)
        .build()
        .map_err(|e| format!("build HTTP client: {e}"))?;

    let mut req = client.get(README_URL_EN);
    if let Some(et) = etag {
        req = req.header(reqwest::header::IF_NONE_MATCH, et);
    }

    let resp = req.send().map_err(|e| format!("GET {README_URL_EN}: {e}"))?;
    let status = resp.status();
    let new_etag = resp
        .headers()
        .get(reqwest::header::ETAG)
        .and_then(|v| v.to_str().ok())
        .map(String::from);

    if status.as_u16() == 304 {
        return Ok(FetchOutcome::NotModified);
    }
    if !status.is_success() {
        return Err(format!("HTTP {}", status.as_u16()));
    }

    let bytes = resp
        .bytes()
        .map_err(|e| format!("read body: {e}"))?;
    if bytes.len() > MAX_BODY_BYTES {
        return Err(format!(
            "body {} exceeds {} byte cap",
            bytes.len(),
            MAX_BODY_BYTES
        ));
    }
    let body = String::from_utf8(bytes.to_vec())
        .map_err(|e| format!("non-utf8 body: {e}"))?;
    Ok(FetchOutcome::Updated { body, etag: new_etag })
}

/// Parse the awesome-dsh-plugin README into structured entries.
///
/// Format expected:
/// ```text
/// ## Plugins
///
/// ### UI Enhancements
///
/// * [name](url) - description.
/// ```
///
/// Sections before `## Plugins` (TOC, header banners, contributing notes)
/// are skipped. Sub-headers (`####`) are ignored. List items not matching
/// the `[name](url) - description.` pattern are silently dropped.
pub fn parse_readme(markdown: &str) -> Result<Vec<AwesomeEntry>, String> {
    let mut entries = Vec::new();
    let mut in_plugins = false;
    let mut current_label = String::new();
    let mut current_slug: Option<&'static str> = None;

    for raw_line in markdown.lines() {
        let line = raw_line.trim_end();
        if !in_plugins {
            if line == "## Plugins" {
                in_plugins = true;
            }
            continue;
        }

        if let Some(label) = line.strip_prefix("### ") {
            current_label = label.trim().to_string();
            current_slug = category_slug(current_label.as_str());
            continue;
        }

        // Stop at the next top-level (##) header — keeps us out of
        // "Badge", "Disclaimer", "Contributing" sections.
        if line.starts_with("## ") {
            break;
        }

        // List items can be `- [name](url)` or `* [name](url)` depending
        // on the generator's mood. Indented bullets belong to the TOC,
        // so we only accept un-indented entries.
        let entry_line = if let Some(rest) = line.strip_prefix("- ") {
            rest
        } else if let Some(rest) = line.strip_prefix("* ") {
            rest
        } else {
            continue;
        };
        let Some(slug) = current_slug else {
            continue;
        };
        match parse_entry(entry_line, slug, &current_label) {
            Ok(entry) => entries.push(entry),
            Err(e) => log::debug!("skip entry line: {e}"),
        }
    }

    if entries.is_empty() {
        return Err("no entries parsed from README".into());
    }
    Ok(entries)
}

fn parse_entry(line: &str, slug: &str, label: &str) -> Result<AwesomeEntry, String> {
    // [name](url) - description.
    let (link, rest) = line
        .split_once(" - ")
        .ok_or_else(|| "missing ' - ' separator".to_string())?;
    let (name, url_part) = link
        .split_once("](")
        .ok_or_else(|| "missing '](' link opener".to_string())?;
    let name = name.strip_prefix('[').unwrap_or(name).to_string();
    let url = url_part
        .split_once(')')
        .ok_or_else(|| "missing ')' link closer".to_string())?
        .0
        .to_string();
    let description = rest.trim().trim_end_matches('.').to_string();
    if name.is_empty() || url.is_empty() || description.is_empty() {
        return Err("empty name/url/description".into());
    }
    Ok(AwesomeEntry {
        id: name.clone(),
        name,
        url,
        category: slug.to_string(),
        category_label: label.to_string(),
        description,
    })
}

fn category_slug(header: &str) -> Option<&'static str> {
    // Order doesn't matter — we match the entire trimmed header.
    match header {
        "UI Enhancements" => Some("ui"),
        "Usage & Billing" => Some("usage"),
        "Themes & Appearance" => Some("theme"),
        "Models & Providers" => Some("model"),
        "Sessions & Messages" => Some("session"),
        "Memory" => Some("memory"),
        "Tools & Capabilities" => Some("tools"),
        "Browser & Web" => Some("browser"),
        "Vision & Multimodal" => Some("vision"),
        "Voice & Audio" => Some("voice"),
        "Docs & Rendering" => Some("docs"),
        "Skills" => Some("skill"),
        "Workflow & Automation" => Some("workflow"),
        "Git & Code Review" => Some("git"),
        "Notifications & Integrations" => Some("notify"),
        "Development & Runtime" => Some("dev"),
        "Security & Permissions" => Some("security"),
        "Remote & Mobile" => Some("remote"),
        "Plugin Markets & Managers" => Some("market"),
        "Just for Fun" => Some("fun"),
        _ => None,
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
# Awesome DSH Plugin

banner text here.

## Plugins

<!-- BEGIN PLUGINS -->
### UI Enhancements

- [foo/dsh-bar](https://github.com/foo/dsh-bar) - Does bar.
- [owner/repo#sub](https://github.com/owner/repo/tree/main/packages/sub) - Sub plugin.

### Git & Code Review

* [baz/dsh-qux](https://github.com/baz/dsh-qux) - Review helper.

## Badge

- [badgen](https://badgen.net) - irrelevant.
";

    #[test]
    fn parses_all_categories() {
        let entries = parse_readme(SAMPLE).expect("parse");
        assert_eq!(entries.len(), 3);

        let bar = &entries[0];
        assert_eq!(bar.id, "foo/dsh-bar");
        assert_eq!(bar.name, "foo/dsh-bar");
        assert_eq!(bar.url, "https://github.com/foo/dsh-bar");
        assert_eq!(bar.category, "ui");
        assert_eq!(bar.category_label, "UI Enhancements");
        assert_eq!(bar.description, "Does bar");

        let sub = &entries[1];
        assert_eq!(sub.id, "owner/repo#sub");
        assert_eq!(sub.category, "ui");

        let qux = &entries[2];
        assert_eq!(qux.category, "git");
        assert_eq!(qux.category_label, "Git & Code Review");
    }

    #[test]
    fn stops_at_top_level_header() {
        let md = "## Plugins\n\n### Memory\n\n- [x/y](https://github.com/x/y) - thing.\n\n## Badge\n\n- [badgen](https://b.b) - x.\n";
        let entries = parse_readme(md).expect("parse");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "x/y");
    }

    #[test]
    fn skips_unknown_category() {
        let md = "## Plugins\n\n### Mystery Section\n\n- [x/y](https://github.com/x/y) - thing.\n\n### Tools & Capabilities\n\n- [a/b](https://github.com/a/b) - real tool.\n";
        let entries = parse_readme(md).expect("parse");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "a/b");
    }

    #[test]
    fn ignores_indented_toc_bullets() {
        // TOC bullets under ## Plugins are indented; real entries are flush-left.
        let md = "## Plugins\n\n<!-- BEGIN TOC -->\n  - [Foo](#foo)\n    - [Bar](#bar)\n<!-- END TOC -->\n\n### UI Enhancements\n\n- [foo/dsh-bar](https://github.com/foo/dsh-bar) - Real entry.\n";
        let entries = parse_readme(md).expect("parse");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "foo/dsh-bar");
    }

    #[test]
    fn category_slug_table_matches_kebab_values() {
        // The contributing guide enumerates these exact slugs; if any
        // header in the README drifts away from the table, we silently
        // skip that section instead of guessing.
        for header in [
            "UI Enhancements",
            "Usage & Billing",
            "Themes & Appearance",
            "Models & Providers",
            "Sessions & Messages",
            "Memory",
            "Tools & Capabilities",
            "Browser & Web",
            "Vision & Multimodal",
            "Voice & Audio",
            "Docs & Rendering",
            "Skills",
            "Workflow & Automation",
            "Git & Code Review",
            "Notifications & Integrations",
            "Development & Runtime",
            "Security & Permissions",
            "Remote & Mobile",
            "Plugin Markets & Managers",
            "Just for Fun",
        ] {
            assert!(category_slug(header).is_some(), "missing slug for {header}");
        }
    }

    #[test]
    fn parse_entry_rejects_malformed() {
        assert!(parse_entry("[foo](https://github.com/foo) - bar.", "ui", "UI Enhancements").is_ok());
        assert!(parse_entry("not a list item", "ui", "UI Enhancements").is_err());
        assert!(parse_entry("[foo](https://github.com/foo)", "ui", "UI Enhancements").is_err());
    }
}