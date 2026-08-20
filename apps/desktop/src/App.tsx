import { useEffect, useState } from "react";
import "./styles/aurora.css";
import { Lockup } from "./components/brand/Lockup";

/**
 * Main window placeholder. The Tauri webview navigates to the running
 * `@deepseek-ai/dsh` web frontend as soon as the sidecar reports readiness,
 * so this screen is a brief transition state — a cream canvas with the
 * Aurora lockup and a quiet "starting harness" hint.
 *
 * The "插件中心" button stays visible during the transition so the user
 * can preview the plugin catalog without waiting for the harness UI.
 */
function App() {
  const [hostUrl, setHostUrl] = useState<string | null>(null);

  useEffect(() => {
    import("@tauri-apps/api/core")
      .then(({ invoke }) => invoke<string | null>("get_host_url"))
      .then((u) => {
        if (typeof u === "string") setHostUrl(u);
      })
      .catch(() => {});
  }, []);

  const openPlugins = () => {
    import("@tauri-apps/api/core")
      .then(({ invoke }) => invoke("show_plugins_window"))
      .catch(() => {});
  };

  return (
    <div className="boot">
      <Lockup markHeight={48} withSub tone="navy" />
      <div className="boot__hint">starting harness…</div>
      <div className="boot__url" title={hostUrl ?? ""}>
        {hostUrl ?? ""}
      </div>
      <button className="boot__plugins" onClick={openPlugins}>
        打开插件中心 · Open Plugin Center
      </button>
    </div>
  );
}

export default App;