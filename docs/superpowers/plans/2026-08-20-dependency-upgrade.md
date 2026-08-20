# Dependency Upgrade Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Upgrade Aurora's JavaScript and Rust dependencies to the latest compatible stable releases, reduce known vulnerabilities, and prove the result with builds, tests, and audits.

**Architecture:** Keep the existing pnpm workspace and Tauri 2/Rust crate boundaries unchanged. Update direct manifests and regenerated lockfiles, then make only narrowly scoped compatibility fixes required by upgraded APIs or toolchains. Preserve the dsh sidecar readiness protocol, Tauri window state machine, loopback-only WebView policy, and plugin-center contracts.

**Tech Stack:** pnpm workspace, Node.js, React, Vite, TypeScript, Tauri 2, Rust/Cargo, reqwest with rustls, pnpm audit, cargo audit.

## Global Constraints

- Upgrade to latest stable releases; do not select prerelease versions.
- Do not change Aurora product behavior or architecture.
- `@deepseek-ai/dsh` must remain compatible with the sidecar launcher and fixed `web --port 0` semantics.
- Preserve `127.0.0.1`/`localhost` readiness URL validation and the two-window splash/main state machine.
- Renderer/plugin-center protocol remains unchanged.
- User-visible strings and brand color constraints are unrelated and must not be altered.
- Do not claim all vulnerabilities are fixed unless audit output proves it; report residual findings with dependency paths and severity.

---

### Task 1: Establish upgrade tooling and baseline

**Files:**
- Modify: `package.json` only if the package-manager declaration must be corrected
- Modify: `apps/desktop/package.json` only if package scripts need a compatibility adjustment
- Inspect: `pnpm-lock.yaml`, `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/Cargo.lock`

**Interfaces:**
- Produces a reproducible Node/pnpm/Cargo command set and captured baseline audit/build results for later tasks.

- [ ] **Step 1: Verify available toolchains**

Run:

```bash
node --version
corepack --version
cargo --version
rustc --version
```

Expected: Node satisfies the manifest engine (`>=20.10`), Cargo/Rust are installed, and any missing tool is explicitly recorded rather than worked around by changing project requirements.

- [ ] **Step 2: Enable the declared pnpm version**

Run:

```bash
corepack enable
corepack prepare pnpm@latest --activate
pnpm --version
```

Expected: pnpm runs. If the environment forbids Corepack activation, use an already installed compatible pnpm or report the blocker; do not hand-edit the lockfile.

- [ ] **Step 3: Capture baseline checks**

Run:

```bash
pnpm install --frozen-lockfile
pnpm --filter @aurora/desktop run typecheck
pnpm --filter @aurora/desktop run build
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib
pnpm audit --json > audit-baseline.json || true
cargo audit --json > cargo-audit-baseline.json || true
```

Expected: results are captured for comparison. Temporary JSON reports are not committed.

- [ ] **Step 4: Commit only required tooling metadata changes**

Run:

```bash
git add package.json apps/desktop/package.json
 git commit -m "chore: prepare dependency upgrade tooling"
```

Expected: commit is created only if those manifests changed; otherwise leave the tree unchanged.

---

### Task 2: Upgrade JavaScript workspace dependencies

**Files:**
- Modify: `package.json`
- Modify: `apps/desktop/package.json`
- Modify: `pnpm-lock.yaml`

**Interfaces:**
- Produces a regenerated pnpm lockfile whose importer specs match both manifests and whose resolved packages are stable releases.

- [ ] **Step 1: List current and latest stable versions**

Run:

```bash
pnpm outdated --long || true
pnpm view react version
pnpm view react-dom version
pnpm view vite version
pnpm view typescript version
pnpm view @tauri-apps/api version
pnpm view @tauri-apps/cli version
pnpm view @tauri-apps/plugin-opener version
pnpm view @deepseek-ai/dsh version
```

Expected: record latest stable versions and identify any prerelease-only latest tag; do not select prerelease tags.

- [ ] **Step 2: Update workspace manifests through pnpm**

Run:

```bash
pnpm update --latest --recursive
```

If a package is intentionally held at a compatible stable version, update its manifest explicitly and document the compatibility reason in the final report. Do not use `pnpm update --latest` to silently replace a prerelease dsh version.

- [ ] **Step 3: Regenerate and validate the lockfile**

Run:

```bash
pnpm install --lockfile-only
pnpm install --frozen-lockfile
pnpm list --depth 0 -r
```

Expected: frozen install succeeds and every workspace importer resolves from the lockfile.

- [ ] **Step 4: Check dsh and sidecar assumptions**

Inspect `scripts/stage-dsh-sidecar.sh` and run:

```bash
pnpm --filter @aurora/desktop run stage:sidecar
```

Expected: the script still resolves the installed dsh CLI entry point and emits the expected platform sidecar artifacts without changing the required `web --port 0` invocation.

- [ ] **Step 5: Commit JavaScript dependency changes**

Run:

```bash
git add package.json apps/desktop/package.json pnpm-lock.yaml
 git commit -m "chore: upgrade JavaScript dependencies"
```

---

### Task 3: Repair JavaScript compatibility and verify the frontend

**Files:**
- Modify: only files identified by compiler output; likely `apps/desktop/tsconfig*.json`, `apps/desktop/vite.config.*`, or source imports
- Test: existing TypeScript/Vite build commands

**Interfaces:**
- Consumes the upgraded workspace from Task 2.
- Produces a type-safe production frontend without changing runtime behavior.

- [ ] **Step 1: Run the typecheck and record the first failure**

Run:

```bash
pnpm --filter @aurora/desktop run typecheck
```

Expected: either PASS or a concrete compiler diagnostic caused by an upgraded API/type package.

- [ ] **Step 2: Apply the smallest compatibility correction**

For each diagnostic, update only the named import, type, compiler option, or Vite/Tauri configuration. Preserve existing behavior and do not add broad type suppression (`any`, `skipLibCheck`, or `@ts-ignore`) unless the upgraded package itself requires it and the exact suppression is documented.

- [ ] **Step 3: Verify typecheck and production build**

Run:

```bash
pnpm --filter @aurora/desktop run typecheck
pnpm --filter @aurora/desktop run build
```

Expected: both commands exit 0 and Vite emits the production bundle.

- [ ] **Step 4: Commit compatibility fixes**

Run:

```bash
git add apps/desktop
 git commit -m "fix: adapt frontend to upgraded dependencies"
```

---

### Task 4: Upgrade Rust dependencies and lockfile

**Files:**
- Modify: `apps/desktop/src-tauri/Cargo.toml`
- Modify: `apps/desktop/src-tauri/Cargo.lock`

**Interfaces:**
- Produces a Cargo lockfile resolved against current stable crates while preserving Tauri 2 APIs and rustls-based reqwest behavior.

- [ ] **Step 1: Inspect available outdated crates and advisories**

Run:

```bash
cargo outdated --manifest-path apps/desktop/src-tauri/Cargo.toml || true
cargo audit --manifest-path apps/desktop/src-tauri/Cargo.lock --json > cargo-audit-before.json || true
```

Expected: identify direct and transitive upgrades; temporary reports remain untracked.

- [ ] **Step 2: Update direct stable version constraints**

Edit `apps/desktop/src-tauri/Cargo.toml` only where a newer stable release is available and compatible with Tauri 2. Keep `reqwest` with `default-features = false` and `rustls-tls`, and retain serde derive support.

- [ ] **Step 3: Regenerate the lockfile**

Run:

```bash
cargo update --manifest-path apps/desktop/src-tauri/Cargo.toml
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml
```

Expected: Cargo resolves and compiles the updated dependency graph. If a crate requires a newer Rust toolchain unavailable in the environment, report the exact minimum and do not fake a lockfile update.

- [ ] **Step 4: Commit Rust dependency changes**

Run:

```bash
git add apps/desktop/src-tauri/Cargo.toml apps/desktop/src-tauri/Cargo.lock
 git commit -m "chore: upgrade Rust dependencies"
```

---

### Task 5: Repair Rust compatibility and run native tests

**Files:**
- Modify: only Rust source/config files named by compiler diagnostics
- Test: `apps/desktop/src-tauri/src/**/*.rs` existing unit tests

**Interfaces:**
- Consumes the upgraded Cargo graph from Task 4.
- Produces a compiling Tauri library with readiness and supervisor tests intact.

- [ ] **Step 1: Run check and library tests**

Run:

```bash
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib
```

Expected: both pass or provide concrete API/trait diagnostics.

- [ ] **Step 2: Apply minimal Rust API fixes**

Update only code required by compiler diagnostics. Preserve sidecar command arguments, readiness validation, splash/main visibility order, and plugin capability boundaries. Do not relax URL validation or introduce unsafe process handling.

- [ ] **Step 3: Re-run native verification**

Run:

```bash
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib
```

Expected: format check, compile, and all library tests pass.

- [ ] **Step 4: Commit Rust compatibility fixes**

Run:

```bash
git add apps/desktop/src-tauri
 git commit -m "fix: adapt Rust shell to upgraded crates"
```

---

### Task 6: Audit, regression verification, and report residual vulnerabilities

**Files:**
- Create: `docs/DEPENDENCY_UPGRADE_REPORT.md`
- Do not commit: temporary `audit-*.json` files

**Interfaces:**
- Consumes final manifests/lockfiles and passing build/test outputs.
- Produces an auditable summary of versions, commands, results, and unresolved advisories.

- [ ] **Step 1: Run final install, checks, and audits**

Run:

```bash
pnpm install --frozen-lockfile
pnpm --filter @aurora/desktop run typecheck
pnpm --filter @aurora/desktop run build
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib
pnpm audit --json > audit-final.json || true
cargo audit --manifest-path apps/desktop/src-tauri/Cargo.lock --json > cargo-audit-final.json || true
git diff --check HEAD~5..HEAD
```

Expected: install/build/test checks pass. Audit exit codes may be nonzero; retain their output for report analysis.

- [ ] **Step 2: Write the final dependency report**

Document exact before/after direct versions, lockfile changes, verification commands/results, and each residual advisory with package, severity, dependency path, fixed version if known, and mitigation. State explicitly when an audit tool was unavailable.

- [ ] **Step 3: Confirm sidecar protocol remains unchanged**

Review the final diff for `scripts/stage-dsh-sidecar.sh`, `host_supervisor.rs`, readiness parsing, Tauri capabilities, and window setup. Reject any accidental change to `web --port 0`, loopback URL restrictions, or splash/main visibility sequencing.

- [ ] **Step 4: Commit the report**

Run:

```bash
git add docs/DEPENDENCY_UPGRADE_REPORT.md
git commit -m "docs: report dependency upgrade verification"
```

- [ ] **Step 5: Review final status**

Run:

```bash
git status --short
git log --oneline -8
```

Expected: only intentional commits exist and the working tree is clean.
