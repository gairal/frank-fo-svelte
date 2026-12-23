# GEMINI.md

## Project structure

Single-package Svelte 5 + Vite 8 + Tailwind CSS 4 + TypeScript 7 SPA managed with Bun.

```sh
src/          # Application source (components, stores, types, styles)
test/         # Test setup, fetch mock, and fixtures
public/       # Static assets
```

## Setup commands

- Install deps: `bun install`
- Start dev server: `bun dev`
- Run single test file: `bun run test src/components/Header/__tests__/index.test.ts`
- NEVER use `npx` or `node`. ALWAYS use `bunx` and `bun` instead.

## Commands

| Command             | What it does                               |
| ------------------- | ------------------------------------------ |
| `bun dev`           | Starts Vite dev server                     |
| `bun run build`     | Production Vite + PWA build                |
| `bun run test`      | Runs Vitest suite                          |
| `bun run typecheck` | TypeScript checking (`tsc --noEmit`)       |
| `bun run check`     | Svelte type checking (`svelte-check`)      |
| `bun lint`          | Biome check (errors, warnings, and format) |
| `bun run fallow`    | Fallow dead-code / duplication analysis    |

## Rules

### Testing

- Run tests for affected files before opening a PR; use `CI=true bun run test` when running the full suite.

### Lint & Typecheck

- Biome (`bun lint`) and Fallow (`bunx fallow audit`) run automatically via Husky on commit.
- Biome CI enforces `--error-on-warnings` (0 errors, 0 warnings, 0 infos) and sorted keys/imports.

### Git

- NEVER commit or push directly to `main`. Create a new branch and open a PR instead.
- Use conventional commit messages (e.g. `feat:`, `fix:`, `chore:`).

### TypeScript

- Keep strict mode clean; never use `any` unless unavoidable.
- In tests, prefer `@ts-expect-error`, a narrower type, or `unknown` over `any` casts.
