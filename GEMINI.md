# GEMINI.md

## Project structure

Bun + Cargo workspace monorepo for `frank.gairal.com`.

```sh
crates/
  api/        # RESTful API (Rust + Axum + Firestore REST v1)
  types/      # Source-of-truth DTOs, exports TS bindings via ts-rs

packages/
  types/      # Generated TypeScript bindings from crates/types
  web/        # Svelte 5 + Vite 8 + Tailwind CSS 4 + TypeScript 7 SPA
```

## Setup commands

- Install JS deps: `bun install`
- Generate TS types from Rust: `bun run types:gen`
- Start web dev server: `bun run dev:web`
- Start API dev server: `bun run dev:api`
- Run single web test file: `bun run test:web src/components/Header/__tests__/index.test.ts`
- Run Rust API tests: `cargo test -p frank-api`
- NEVER use `npx` or `node`. ALWAYS use `bunx` and `bun` instead.

## Commands

| Command                                                 | What it does                               |
| ------------------------------------------------------- | ------------------------------------------ |
| `bun run dev:api`                                       | Starts Axum API (`cargo run -p frank-api`) |
| `bun run dev:web`                                       | Starts Vite dev server for `@frank/web`    |
| `bun run build`                                         | Builds JS/TS workspaces                    |
| `bun run build:api`                                     | Builds Rust API crate                      |
| `bun run test`                                          | Runs JS/TS workspace tests                 |
| `bun run test:api`                                      | Runs Rust API tests                        |
| `bun run typecheck`                                     | TypeScript checking for JS/TS workspaces   |
| `bun run check`                                         | Svelte type checking (`svelte-check`)      |
| `bun lint`                                              | Biome check (errors, warnings, and format) |
| `bun run lint:fix`                                      | Biome check and auto-fix                   |
| `bun run fallow`                                        | Fallow dead-code / duplication analysis    |
| `bun run types:gen`                                     | Regenerates `packages/types/generated/*`   |
| `cargo test --workspace`                                | Runs all Rust tests                        |
| `cargo clippy --workspace --all-targets -- -D warnings` | Lints Rust workspace                       |
| `cargo fmt --all`                                       | Formats Rust workspace                     |

## Rules

### Testing

- Run tests for affected files before opening a PR; use `CI=true bun run test` when running the full JS/TS suite.

### Lint & Typecheck

- Biome (`bun lint:fix`), `typecheck`, `check`, and Fallow (`bunx fallow audit`) run automatically via Husky on commit.
- Biome CI enforces `--error-on-warnings` (0 errors, 0 warnings, 0 infos) and sorted keys/imports.

### Rust

- Regenerate `packages/types/generated/` with `bun run types:gen` whenever `crates/types` changes.
- Keep `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` clean.

### Git

- NEVER commit or push directly to `main`. Create a new branch and open a PR instead.
- Use conventional commit messages (e.g. `feat:`, `fix:`, `chore:`), enforced by `commitlint`.

### TypeScript

- Keep strict mode clean; never use `any` unless unavoidable.
- In tests, prefer `@ts-expect-error`, a narrower type, or `unknown` over `any` casts.
