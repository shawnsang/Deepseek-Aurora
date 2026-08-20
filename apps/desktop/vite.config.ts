import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Tauri dev server — see https://tauri.app/start/frontend/vite/
const host = process.env.TAURI_DEV_HOST;

export default defineConfig(async () => ({
  plugins: [react()],
  // Vite options tailored for Tauri development.
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? { protocol: "ws", host, port: 1421 }
      : undefined,
    watch: {
      // Don't reload when Rust files change (Tauri handles those).
      ignored: ["**/src-tauri/**"],
    },
  },
  // Multi-window: splash.html sits in `public/` and is served verbatim by
  // Vite at /splash.html (dev) and copied to dist/splash.html (build) —
  // it doesn't need a Rollup entry. plugins.html pulls in its own React
  // bundle, so it's registered here.
  build: {
    rollupOptions: {
      input: {
        main: "index.html",
        plugins: "plugins.html",
      },
    },
  },
  // Allow Vite to resolve the @tauri-apps/api import in the splash
  // window's <script type="module"> block.
  optimizeDeps: {
    include: ["@tauri-apps/api/core"],
  },
}));