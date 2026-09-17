#!/usr/bin/env node
/**
 * Stage the Windows runtime bundle for the Aurora installer.
 *
 * Copies the full `@deepseek-ai/dsh` production dependency closure plus the
 * portable Node runtime into `apps/desktop/src-tauri/resources/`, then
 * compiles the thin Rust shim `binaries/sidecar-dsh.rs` into
 * `dsh-x86_64-pc-windows-msvc.exe` so Tauri can spawn the sidecar on Windows
 * (CreateProcessW can't exec a `.cmd`/`.js` shebang file — it needs a real
 * executable; the shim re-`exec`s portable node on `dsh-entry.mjs` and
 * forwards stdio so the readiness line reaches the supervisor).
 *
 * Layout produced:
 *   src-tauri/
 *     binaries/dsh-x86_64-pc-windows-msvc.exe   <- compiled sidecar shim
 *     binaries/sidecar-dsh.rs                   <- shim source (rustc input)
 *     resources/
 *       node/node.exe                           <- portable Node 22 LTS
 *       dsh/node_modules/...                    <- flattened prod+peer closure
 *       dsh/dsh-entry.mjs                       <- stable ESM entry shim
 */
import fs from "node:fs";
import path from "node:path";
import https from "node:https";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const REPO = path.resolve(__dirname, "..");
const SRC_TAURI = path.join(REPO, "apps", "desktop", "src-tauri");
const RES = path.join(SRC_TAURI, "resources");
const BIN = path.join(SRC_TAURI, "binaries");
const TRIPLE = "x86_64-pc-windows-msvc";

const NODE_VERSION = process.env.AURORA_NODE_VERSION || "22.19.0"; // dsh requires ^22.19 || >=24
const NODE_ZIP = `node-v${NODE_VERSION}-win-x64.zip`;
const NODE_URL = `https://nodejs.org/dist/v${NODE_VERSION}/${NODE_ZIP}`;

function log(...a) { console.log("[stage-win]", ...a); }
function fail(...a) { console.error("[stage-win] ERROR:", ...a); process.exit(1); }

function ensureDir(d) { fs.mkdirSync(d, { recursive: true }); }
function rmrf(d) { try { fs.rmSync(d, { recursive: true, force: true }); } catch {} }

/** Resolve a package's real dir under the pnpm store (follows symlink). */
function pkgDir(name) {
  const p = path.join(REPO, "node_modules", name);
  try { return fs.realpathSync(p); } catch { return null; }
}

/** Read a package.json without requiring it through the cache. */
function readPkg(name) {
  const d = pkgDir(name);
  if (!d) return null;
  try { return JSON.parse(fs.readFileSync(path.join(d, "package.json"))); } catch { return null; }
}

/** Full production dependency closure of @deepseek-ai/dsh.
 *
 * pnpm installs peer deps into `node_modules/.pnpm/<pkg>@<ver>_<peer-hash>/`
 * but does NOT materialise them as top-level `node_modules/<pkg>` links when
 * the peer is "satisfied" through the store. ESM `import` resolution inside
 * the staged tree looks for `node_modules/@deepseek-ai/cordis-plugin-group`
 * next to the importing package — so we must walk `dependencies`,
 * `optionalDependencies`, AND `peerDependencies` (skipping only peers marked
 * `peerDependenciesMeta.<name>.optional === true`), then copy each resolved
 * real dir into the flattened `resources/dsh/node_modules`.
 */
function closure(rootName) {
  const seen = new Set();
  const stack = [rootName];
  while (stack.length) {
    const n = stack.pop();
    if (seen.has(n)) continue;
    seen.add(n);
    const pj = readPkg(n);
    if (!pj) continue;
    for (const d of Object.keys(pj.dependencies || {})) stack.push(d);
    for (const d of Object.keys(pj.optionalDependencies || {})) stack.push(d);
    const meta = pj.peerDependenciesMeta || {};
    for (const d of Object.keys(pj.peerDependencies || {})) {
      if (meta[d] && meta[d].optional === true) continue; // e.g. cordis-plugin-hmr
      stack.push(d);
    }
  }
  return [...seen];
}

/** Recursively copy a directory, dereferencing pnpm symlinks. */
function copyDir(src, dst) {
  ensureDir(dst);
  for (const e of fs.readdirSync(src, { withFileTypes: true })) {
    const s = path.join(src, e.name);
    const t = path.join(dst, e.name);
    if (e.isDirectory()) {
      if (e.name === "node_modules") { copyDir(s, t); continue; }
      copyDir(s, t);
    } else if (e.isSymbolicLink()) {
      const real = fs.realpathSync(s);
      if (fs.statSync(real).isDirectory()) copyDir(real, t); else fs.copyFileSync(real, t);
    } else {
      fs.copyFileSync(s, t);
    }
  }
}

function download(url, dest) {
  return new Promise((resolve, reject) => {
    const file = fs.createWriteStream(dest);
    https.get(url, (res) => {
      if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
        file.close(); fs.unlinkSync(dest);
        return download(res.headers.location, dest).then(resolve, reject);
      }
      if (res.statusCode !== 200) return reject(new Error(`HTTP ${res.statusCode} for ${url}`));
      res.pipe(file);
      file.on("finish", () => file.close(resolve));
    }).on("error", reject);
  });
}

function extractZip(zipPath, outDir) {
  ensureDir(outDir);
  execSync(`powershell -NoProfile -Command "Expand-Archive -Force -LiteralPath '${zipPath}' -DestinationPath '${outDir}'"`, { stdio: "inherit" });
}

async function stageNode() {
  const nodeDir = path.join(RES, "node");
  const nodeExe = path.join(nodeDir, "node.exe");
  if (fs.existsSync(nodeExe)) { log("node already staged:", NODE_VERSION); return; }
  ensureDir(nodeDir);
  const tmp = path.join(RES, NODE_ZIP);
  log("downloading", NODE_URL);
  await download(NODE_URL, tmp);
  const extractTo = path.join(RES, "_node_extract");
  rmrf(extractTo);
  extractZip(tmp, extractTo);
  const inner = path.join(extractTo, `node-v${NODE_VERSION}-win-x64`);
  for (const f of fs.readdirSync(inner)) fs.renameSync(path.join(inner, f), path.join(nodeDir, f));
  rmrf(extractTo); fs.unlinkSync(tmp);
  log("staged portable node ->", nodeExe);
}

function stageDshModules() {
  const dshRes = path.join(RES, "dsh");
  const nm = path.join(dshRes, "node_modules");
  rmrf(dshRes);
  ensureDir(nm);
  const pkgs = closure("@deepseek-ai/dsh");
  let copied = 0;
  for (const name of pkgs) {
    const src = pkgDir(name);
    if (!src) continue;
    const dst = path.join(nm, name);
    copyDir(src, dst);
    copied++;
  }
  log(`copied ${copied} packages into resources/dsh/node_modules`);

  // Stable entry shim — dsh bin.js resolves its own profile tree relative to
  // the package layout, so invoke it through its real path inside resources.
  const entry = path.join(dshRes, "dsh-entry.mjs");
  fs.writeFileSync(entry,
    `// Generated launcher — keeps argv[1] pointing at a real file under resources.\n` +
    `// bin.js is ESM and does its own commander parsing; we just need to import it\n` +
    `// with process.argv already set to [node, entry, ...rest] by the .cmd wrapper.\n` +
    `import { createRequire } from 'node:module';\n` +
    `import { pathToFileURL } from 'node:url';\n` +
    `import { fileURLToPath } from 'node:url';\n` +
    `import path from 'node:path';\n` +
    `globalThis.require = createRequire(import.meta.url);\n` +
    `const here = path.dirname(fileURLToPath(import.meta.url));\n` +
    `await import(pathToFileURL(path.join(here, 'node_modules', '@deepseek-ai', 'dsh', 'lib', 'bin.js')).href);\n`
  );
  log("wrote entry shim", entry);
}

function stageLauncher() {
  ensureDir(BIN);
  // Windows needs a real `.exe` for `CreateProcessW` — Tauri auto-suffixes
  // externalBin entries with `.exe` on this platform, so we compile the thin
  // Rust shim (binaries/sidecar-dsh.rs) rather than emit a `.cmd`.
  const src = path.join(BIN, "sidecar-dsh.rs");
  const target = path.join(BIN, `dsh-${TRIPLE}.exe`);
  // Prefer an explicit RUSTC env override; fall back to ~/.cargo/bin/rustc.exe
  // (the rustup toolchain dir isn't always on PATH when running under pnpm).
  const rustc = process.env.RUSTC
    || path.join(process.env.USERPROFILE || process.env.HOME || "", ".cargo", "bin", "rustc.exe");
  try {
    execSync(
      `"${rustc}" --edition=2021 -C opt-level=2 -o "${target}" "${src}"`,
      { stdio: "inherit" }
    );
  } catch (e) {
    fail("rustc failed to build sidecar shim:", e.message || e);
  }
  // rustc leaves a .pdb next to the exe — not needed in the bundle.
  rmrf(path.join(BIN, `dsh-${TRIPLE}.pdb`));
  log("built sidecar", target);
}

(async () => {
  try {
    await stageNode();
    stageDshModules();
    stageLauncher();
    log("done. bundle ready under src-tauri/{resources,binaries}");
  } catch (e) {
    fail(e && e.message ? e.message : e);
  }
})();
