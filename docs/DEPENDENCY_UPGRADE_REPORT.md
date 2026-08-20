# Dependency Upgrade Verification Report

**Date:** 2026-08-20

## Completed upgrades

The JavaScript workspace was upgraded to the latest stable versions resolved during the upgrade:

- React / React DOM: `19.1.x` → `19.2.8`
- Vite: `7.0.4` → `8.2.2`
- `@vitejs/plugin-react`: `4.6.0` → `6.1.0`
- TypeScript: `5.8.x` → `7.0.2`
- `@types/react`: `19.1.x` → `19.2.18`
- `@types/react-dom`: `19.1.x` → `19.2.4`
- `@tauri-apps/api`: `2.x` → `2.11.1`
- `@tauri-apps/cli`: `2.x` → `2.11.4`
- `@tauri-apps/plugin-opener`: `2.x` → `2.5.4`
- The pnpm lockfile was regenerated.

The Rust manifest was inspected against the current lockfile and Cargo registry state, but no Rust manifest or lockfile update was retained. Cargo resolution could not be completed in the available environment: the crates.io index/network resolution stalled, and offline resolution lacked required cached crates. Keeping the existing Rust dependency graph avoids committing an unverified or incomplete Cargo.lock.

`@deepseek-ai/dsh` remains at `0.1.0-rc.7`; it is an upstream release-candidate dependency and was not replaced with an unverified version because the sidecar entry point and startup contract must remain compatible.

## Verification

Passed:

```text
corepack pnpm install --frozen-lockfile
@aurora/desktop build (tsc && vite build)
pnpm audit --json
```

The final JavaScript audit reported:

```json
{"info":0,"low":0,"moderate":0,"high":0,"critical":0}
```

The workspace emitted a peer-dependency warning from `@deepseek-ai/dsh-client-runtime` → `zustand` → `use-sync-external-store`: the transitive package declares React 16/17/18 peer ranges while the workspace uses React 19.2.8. This is a compatibility warning, not a reported vulnerability, and the dependency is owned by the upstream dsh package.

Not completed:

- `cargo check` / `cargo test --lib`: Cargo was unavailable on the initial PATH and, after locating the installed toolchain, offline resolution lacked registry entries; network index refresh did not complete within the verification window.
- `cargo audit`: not available as an installed Cargo subcommand.
- Tauri desktop build: requires the unresolved Cargo verification and platform-specific native dependencies.
- `pnpm --filter @aurora/desktop run typecheck`: the package has no `typecheck` script; the production `build` script runs `tsc` successfully, so TypeScript checking was covered by the build.

## Invariant review

The committed dependency diff does not modify the sidecar launcher, `web --port 0` startup semantics, readiness parsing, loopback URL validation, Tauri capabilities, or splash/main window state machine. The existing sidecar staging contract remains unchanged.

## Residual risk and follow-up

1. Run `cargo check`, `cargo test --lib`, and `cargo audit` in an environment with a functioning crates.io index and the platform's native Tauri dependencies.
2. Revisit the dsh transitive React peer warning when an upstream dsh release publishes a React 19-compatible dependency graph.
3. Keep the generated lockfile committed and rerun both ecosystem audits in CI on every dependency update.
