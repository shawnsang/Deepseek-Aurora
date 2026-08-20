import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { AuroraMark } from "../components/brand/AuroraMark";

type Capability =
  | "agent"
  | "tool"
  | "model-provider"
  | "skill"
  | "filesystem"
  | "subprocess"
  | "network"
  | "host"
  | "client";

interface Plugin {
  id: string;
  name: string;
  name_en: string;
  description: string;
  description_en: string;
  category: string;
  version: string;
  publisher: string;
  verified: boolean;
  installed: boolean;
  capabilities: Capability[];
  keywords: string[];
  icon_gradient: [string, string];
}

interface PluginDetail extends Plugin {
  changelog: string;
  permissions: string[];
  risk_level: string;
  risk_summary: string;
  downloaded: number;
}

interface InstallResult {
  plugin_id: string;
  version: string;
  status: string;
  message: string;
}

interface CatalogStatus {
  entry_count: number;
  source: "fresh" | "cached" | "stale-cache" | "empty";
  generated_at_ms: number;
}

interface ProfileInfo {
  home: string;
  active: string | null;
  available: string[];
}

interface LocaleInfo {
  code: string;
  label: string;
}

interface TranslationView {
  id: string;
  locale: string;
  name: string | null;
  description: string | null;
  cached: boolean;
}

interface TranslateResult {
  id: string;
  locale: string;
  status: string;
  message: string;
  entry: { name: string; description: string; updated_at_ms: number } | null;
}

const CAPABILITY_LABEL: Record<Capability, { zh: string; en: string }> = {
  agent: { zh: "代理", en: "Agent" },
  tool: { zh: "工具", en: "Tool" },
  "model-provider": { zh: "模型", en: "Model" },
  skill: { zh: "技能", en: "Skill" },
  filesystem: { zh: "文件", en: "Filesystem" },
  subprocess: { zh: "进程", en: "Subprocess" },
  network: { zh: "网络", en: "Network" },
  host: { zh: "宿主", en: "Host" },
  client: { zh: "客户端", en: "Client" },
};

const RISK_LABEL: Record<string, { zh: string; en: string; tone: "low" | "mid" | "high" }> = {
  low: { zh: "低风险", en: "Low risk", tone: "low" },
  medium: { zh: "中风险", en: "Medium risk", tone: "mid" },
  high: { zh: "高风险", en: "High risk", tone: "high" },
};

function classNames(...parts: Array<string | false | null | undefined>) {
  return parts.filter(Boolean).join(" ");
}

function formatDownloaded(n: number): string {
  if (n >= 10000) return `${(n / 10000).toFixed(1)} 万`;
  if (n >= 1000) return `${(n / 1000).toFixed(1)}k`;
  return String(n);
}

function formatAge(generatedAtMs: number): string {
  if (!generatedAtMs) return "从未";
  const diff = Date.now() - generatedAtMs;
  if (diff < 0) return "刚刚";
  const minutes = Math.floor(diff / 60_000);
  if (minutes < 1) return "刚刚";
  if (minutes < 60) return `${minutes} 分钟前`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours} 小时前`;
  const days = Math.floor(hours / 24);
  return `${days} 天前`;
}

function detectSystemLocale(): string {
  if (typeof navigator === "undefined") return "en";
  const raw = navigator.language || (navigator as { userLanguage?: string }).userLanguage || "en";
  return raw;
}

export function PluginCenter() {
  const [all, setAll] = useState<Plugin[]>([]);
  const [results, setResults] = useState<Plugin[]>([]);
  const [query, setQuery] = useState("");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [detail, setDetail] = useState<PluginDetail | null>(null);
  const [detailLoading, setDetailLoading] = useState(false);
  const [installLog, setInstallLog] = useState<InstallResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState<CatalogStatus | null>(null);
  const [refreshing, setRefreshing] = useState(false);
  const [locales, setLocales] = useState<LocaleInfo[]>([]);
  const [locale, setLocale] = useState<string>("en");
  const [translations, setTranslations] = useState<Record<string, TranslationView>>({});
  const [translating, setTranslating] = useState<Set<string>>(new Set());
  const [profile, setProfile] = useState<ProfileInfo | null>(null);

  // Initial load: catalog, cache status, locales, system-locale detection.
  useEffect(() => {
    let cancelled = false;
    invoke<Plugin[]>("list_plugins")
      .then((list) => {
        if (cancelled) return;
        setAll(list);
        setResults(list);
        if (list.length > 0) setSelectedId(list[0].id);
      })
      .catch((e) => !cancelled && setError(String(e)));
    invoke<CatalogStatus>("catalog_status")
      .then((s) => !cancelled && setStatus(s))
      .catch(() => undefined);
    invoke<LocaleInfo[]>("supported_locales")
      .then((ls) => !cancelled && setLocales(ls))
      .catch(() => undefined);
    invoke<ProfileInfo>("dsh_profile_info")
      .then((p) => !cancelled && setProfile(p))
      .catch(() => undefined);
    const detected = detectSystemLocale();
    invoke<string>("normalize_locale_cmd", { raw: detected })
      .then((normalized) => {
        if (!cancelled) setLocale(normalized);
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, []);

  const handleRefresh = async () => {
    if (refreshing) return;
    setRefreshing(true);
    try {
      const s = await invoke<CatalogStatus>("refresh_catalog");
      setStatus(s);
      const list = await invoke<Plugin[]>("list_plugins");
      setAll(list);
      setResults(list);
      if (list.length > 0) setSelectedId(list[0].id);
    } catch (e) {
      setError(String(e));
    } finally {
      setRefreshing(false);
    }
  };

  // Search: debounced recommend call. Empty query → full catalog.
  useEffect(() => {
    const trimmed = query.trim();
    if (trimmed === "") {
      setResults(all);
      return;
    }
    const handle = window.setTimeout(() => {
      invoke<Plugin[]>("recommend_plugins", { query: trimmed, limit: 12 })
        .then(setResults)
        .catch(() => setResults([]));
    }, 120);
    return () => window.clearTimeout(handle);
  }, [query, all]);

  // Detail fetch on selection.
  useEffect(() => {
    if (!selectedId) {
      setDetail(null);
      return;
    }
    let cancelled = false;
    setDetailLoading(true);
    invoke<PluginDetail>("get_plugin_detail", { id: selectedId })
      .then((d) => !cancelled && setDetail(d))
      .catch((e) => !cancelled && setError(String(e)))
      .finally(() => !cancelled && setDetailLoading(false));
    return () => {
      cancelled = true;
    };
  }, [selectedId]);

  // Fetch translation views whenever the visible result set or locale changes.
  const visibleIds = useMemo(() => results.map((p) => p.id), [results]);
  useEffect(() => {
    if (visibleIds.length === 0) return;
    let cancelled = false;
    invoke<TranslationView[]>("list_translations", { locale, ids: visibleIds })
      .then((views) => {
        if (cancelled) return;
        const next: Record<string, TranslationView> = {};
        for (const v of views) next[v.id] = v;
        setTranslations(next);
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [locale, visibleIds.join("|")]);

  const installedCount = useMemo(
    () => all.filter((p) => p.installed).length,
    [all],
  );

  const handleInstall = async (p: Plugin) => {
    try {
      const result = await invoke<InstallResult>("install_plugin", {
        id: p.id,
        version: p.version,
      });
      setInstallLog(result);
      if (result.status === "success") {
        setAll((prev) =>
          prev.map((x) => (x.id === p.id ? { ...x, installed: true } : x)),
        );
        setResults((prev) =>
          prev.map((x) => (x.id === p.id ? { ...x, installed: true } : x)),
        );
      }
    } catch (e) {
      setError(String(e));
    }
  };

  const handleUninstall = async (p: Plugin) => {
    try {
      const result = await invoke<InstallResult>("uninstall_plugin", {
        id: p.id,
      });
      setInstallLog(result);
      if (result.status === "success") {
        setAll((prev) =>
          prev.map((x) => (x.id === p.id ? { ...x, installed: false } : x)),
        );
        setResults((prev) =>
          prev.map((x) => (x.id === p.id ? { ...x, installed: false } : x)),
        );
      }
    } catch (e) {
      setError(String(e));
    }
  };

  const handleTranslateOne = async (id: string) => {
    if (translating.has(id)) return;
    setTranslating((prev) => new Set(prev).add(id));
    try {
      const result = await invoke<TranslateResult>("translate_plugin", {
        id,
        locale,
        sourceEtag: status?.generated_at_ms ? String(status.generated_at_ms) : null,
      });
      if (result.entry) {
        setTranslations((prev) => ({
          ...prev,
          [id]: {
            id,
            locale,
            name: result.entry!.name,
            description: result.entry!.description,
            cached: true,
          },
        }));
      } else {
        setError(result.message);
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setTranslating((prev) => {
        const next = new Set(prev);
        next.delete(id);
        return next;
      });
    }
  };

  const subtitle = useMemo(() => {
    const profileLabel = profile?.active
      ? `profile: ${profile.active}`
      : profile
        ? "no dsh profile"
        : "";
    if (!status) return `${profileLabel} · ${all.length} 个 · 已安装 ${installedCount}`.replace(/^·\s*/, "");
    const age = formatAge(status.generated_at_ms);
    const count = status.entry_count;
    const sourceLabel =
      status.source === "fresh"
        ? "刚刚刷新"
        : status.source === "cached"
          ? age
          : status.source === "stale-cache"
            ? `离线快照 ${age}`
            : "内置 mock";
    const parts = [`${count} 个`, `已安装 ${installedCount}`, sourceLabel];
    if (profileLabel) parts.push(profileLabel);
    return parts.join(" · ");
  }, [status, all.length, installedCount, profile]);

  const isOffline =
    status?.source === "stale-cache" || status?.source === "empty";
  const noProfile = profile !== null && profile.active === null;

  return (
    <div className="pc">
      <header className="pc__head">
        <div className="pc__brand">
          <AuroraMark size={36} title="Aurora" />
          <div>
            <div className="pc__title">插件中心</div>
            <div className="pc__sub">{subtitle}</div>
          </div>
        </div>
        <div className="pc__search">
          <input
            type="search"
            placeholder="搜索插件 · search plugins (git / 翻译 / model)"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            spellCheck={false}
          />
          <select
            className="pc__locale"
            value={locale}
            onChange={(e) => setLocale(e.target.value)}
            title="翻译目标语种 · target locale"
            aria-label="locale"
          >
            {locales.map((l) => (
              <option key={l.code} value={l.code}>
                {l.label}
              </option>
            ))}
          </select>
          <button
            type="button"
            className="pc__refresh"
            onClick={handleRefresh}
            disabled={refreshing}
            title="从 awesome-dsh-plugin 拉取最新目录"
            aria-label="刷新插件目录"
          >
            <span className={refreshing ? "pc__refresh-icon spinning" : "pc__refresh-icon"}>
              ↻
            </span>
          </button>
        </div>
      </header>

      {isOffline && (
        <div className="pc__banner pc__banner--warn">
          <span aria-hidden>⚠</span>
          {status?.source === "empty"
            ? "暂无网络数据，正在回退到内置 mock 目录。点击 ↻ 尝试拉取。"
            : "正在使用离线快照 — 点击 ↻ 刷新尝试更新。"}
        </div>
      )}

      {noProfile && (
        <div className="pc__banner pc__banner--err">
          <span aria-hidden>⚠</span>
          未找到 dsh profile。请先启动 harness（菜单 Aurora → 打开插件中心之外的 web 视图会自动创建 ~/.dsh/profiles/web/），
          再回到插件中心安装插件。
        </div>
      )}

      <main className="pc__body">
        <section className="pc__list">
          {error && <div className="pc__error">{error}</div>}
          {results.length === 0 && !error && (
            <div className="pc__empty">没有匹配项 · no matches for "{query}"</div>
          )}
          <div className="pc__grid">
            {results.map((p) => (
              <PluginCard
                key={p.id}
                plugin={p}
                selected={p.id === selectedId}
                translation={translations[p.id]}
                translating={translating.has(p.id)}
                locale={locale}
                onSelect={() => setSelectedId(p.id)}
                onTranslate={() => handleTranslateOne(p.id)}
              />
            ))}
          </div>
        </section>

        <aside className="pc__detail">
          {detailLoading && <div className="pc__detail-loading">加载中…</div>}
          {detail && !detailLoading && (
            <DetailPanel
              detail={detail}
              translation={translations[detail.id] ?? null}
              translating={translating.has(detail.id)}
              locale={locale}
              onInstall={() => handleInstall(detail)}
              onUninstall={() => handleUninstall(detail)}
              onTranslate={() => handleTranslateOne(detail.id)}
            />
          )}
        </aside>
      </main>

      {installLog && (
        <div
          className={classNames(
            "pc__toast",
            installLog.status === "success" ? "pc__toast--ok" : "pc__toast--err",
          )}
          onAnimationEnd={() => setInstallLog(null)}
        >
          {installLog.message}
        </div>
      )}
    </div>
  );
}

function PluginCard({
  plugin,
  selected,
  translation,
  translating,
  locale,
  onSelect,
  onTranslate,
}: {
  plugin: Plugin;
  selected: boolean;
  translation?: TranslationView;
  translating: boolean;
  locale: string;
  onSelect: () => void;
  onTranslate: () => void;
}) {
  const [from, to] = plugin.icon_gradient;
  const t = translation?.cached ? translation : null;
  const showName = t?.name ?? plugin.name_en;
  const showDesc = t?.description ?? plugin.description_en;
  const localeChanged = translation && !translation.cached && locale !== "en";
  return (
    <button
      type="button"
      onClick={onSelect}
      className={classNames("pc__card", selected && "pc__card--active")}
    >
      <div
        className="pc__card-icon"
        style={{ background: `linear-gradient(135deg, ${from}, ${to})` }}
        aria-hidden="true"
      />
      <div className="pc__card-body">
        <div className="pc__card-title">
          <span className="pc__card-name">{showName}</span>
          {plugin.installed && <span className="pc__badge pc__badge--ok">已安装</span>}
          {plugin.verified && <span className="pc__badge pc__badge--verify">✓</span>}
          {!t?.cached && locale !== "en" && (
            <button
              type="button"
              className={classNames(
                "pc__translate",
                translating && "pc__translate--running",
              )}
              onClick={(e) => {
                e.stopPropagation();
                onTranslate();
              }}
              title={translating ? "翻译中…" : "翻译到当前语种"}
              aria-label="translate"
            >
              {translating ? "…" : "译"}
            </button>
          )}
        </div>
        {!t && localeChanged && (
          <div className="pc__card-name-en">{plugin.name_en}</div>
        )}
        <div className="pc__card-desc">{showDesc}</div>
        {!t && localeChanged && (
          <div className="pc__card-desc-en">{plugin.description_en}</div>
        )}
        <div className="pc__card-meta">
          <span className="pc__card-cat">{plugin.category}</span>
          <span className="pc__card-ver">v{plugin.version}</span>
        </div>
      </div>
    </button>
  );
}

function DetailPanel({
  detail,
  translation,
  translating,
  locale,
  onInstall,
  onUninstall,
  onTranslate,
}: {
  detail: PluginDetail;
  translation: TranslationView | null;
  translating: boolean;
  locale: string;
  onInstall: () => void;
  onUninstall: () => void;
  onTranslate: () => void;
}) {
  const [from, to] = detail.icon_gradient;
  const risk = RISK_LABEL[detail.risk_level] ?? RISK_LABEL["low"];
  const t = translation?.cached ? translation : null;
  const showName = t?.name ?? detail.name_en;
  const showDesc = t?.description ?? detail.description_en;
  const localeChanged = locale !== "en";
  return (
    <div className="pc__panel">
      <div
        className="pc__panel-hero"
        style={{ background: `linear-gradient(135deg, ${from}, ${to})` }}
      >
        <AuroraMark size={56} variant="mono" title="" />
      </div>

      <div className="pc__panel-section">
        <div className="pc__panel-name">{showName}</div>
        {!t && localeChanged && (
          <div className="pc__panel-name-en">{detail.name_en}</div>
        )}
        {!t && locale !== "en" && (
          <button
            type="button"
            className={classNames(
              "pc__translate pc__translate--lg",
              translating && "pc__translate--running",
            )}
            onClick={onTranslate}
            disabled={translating}
          >
            {translating ? "翻译中…" : "译 · Translate"}
          </button>
        )}
      </div>

      <div className="pc__panel-section">
        <div className="pc__label">描述 · Description</div>
        <div className="pc__panel-desc">{showDesc}</div>
        {!t && localeChanged && (
          <div className="pc__panel-desc-en">{detail.description_en}</div>
        )}
      </div>

      <div className="pc__panel-section pc__row">
        <div>
          <div className="pc__label">发布者 · Publisher</div>
          <div className="pc__panel-value">{detail.publisher}</div>
        </div>
        <div>
          <div className="pc__label">版本 · Version</div>
          <div className="pc__panel-value">{detail.version}</div>
        </div>
        <div>
          <div className="pc__label">下载量 · Downloads</div>
          <div className="pc__panel-value">{formatDownloaded(detail.downloaded)}</div>
        </div>
      </div>

      <div className="pc__panel-section">
        <div className="pc__label">能力 · Capabilities</div>
        <div className="pc__chips">
          {detail.capabilities.map((c) => (
            <span key={c} className="pc__chip">
              {CAPABILITY_LABEL[c].zh} · {CAPABILITY_LABEL[c].en}
            </span>
          ))}
        </div>
      </div>

      <div className="pc__panel-section">
        <div className="pc__label">权限 · Permissions</div>
        <div className="pc__chips">
          {detail.permissions.map((perm) => (
            <span key={perm} className="pc__chip pc__chip--mono">
              {perm}
            </span>
          ))}
        </div>
      </div>

      <div className="pc__panel-section">
        <div className="pc__label">风险 · Risk</div>
        <div className={classNames("pc__risk", `pc__risk--${risk.tone}`)}>
          {risk.zh} · {risk.en}
        </div>
        <div className="pc__panel-desc-en">{detail.risk_summary}</div>
      </div>

      <div className="pc__panel-section">
        <div className="pc__label">更新日志 · Changelog</div>
        <div className="pc__panel-desc">{detail.changelog}</div>
      </div>

      <div className="pc__panel-actions">
        {detail.installed ? (
          <button className="pc__btn pc__btn--ghost" onClick={onUninstall}>
            卸载 · Uninstall
          </button>
        ) : (
          <button className="pc__btn pc__btn--primary" onClick={onInstall}>
            安装 · Install
          </button>
        )}
      </div>
    </div>
  );
}

export default PluginCenter;