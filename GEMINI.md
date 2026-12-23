# GEMINI.md

## Project structure

Bun workspace monorepo for `frank.gairal.com`.

```sh
packages/
  api/        # RESTful API (Koa + Firestore + TypeScript)
  web/        # Svelte 5 + Vite 8 + Tailwind CSS 4 + TypeScript 7 SPA
```

## Setup commands

- Install deps: `bun install`
- Start all dev servers: `bun run dev`
- Start web dev server: `bun run dev:web`
- Start API dev server: `bun run dev:api`
- Run single web test file: `bun run test:web src/components/Header/__tests__/index.test.ts`
- Run single API test file: `bun run test:api src/routes/__tests__/work.test.ts`
- NEVER use `npx` or `node`. ALWAYS use `bunx` and `bun` instead.

## Commands

| Command             | What it does                               |
| ------------------- | ------------------------------------------ |
| `bun run dev`       | Starts dev servers for all workspaces      |
| `bun run dev:api`   | Starts Koa API dev server for `@frank/api` |
| `bun run dev:web`   | Starts Vite dev server for `@frank/web`    |
| `bun run build`     | Builds all workspaces                      |
| `bun run test`      | Runs tests for all workspaces              |
| `bun run test:api`  | Runs API Vitest suite                      |
| `bun run test:web`  | Runs web Vitest suite                      |
| `bun run typecheck` | TypeScript checking for all workspaces     |
| `bun run check`     | Svelte type checking (`svelte-check`)      |
| `bun lint`          | Biome check (errors, warnings, and format) |
| `bun run lint:fix`  | Biome check and auto-fix                   |
| `bun run fallow`    | Fallow dead-code / duplication analysis    |

## Rules

### Testing

- Run tests for affected files before opening a PR; use `CI=true bun run test` when running the full suite.

### Lint & Typecheck

- Biome (`bun lint:fix`), `typecheck`, `check`, and Fallow (`bunx fallow audit`) run automatically via Husky on commit.
- Biome CI enforces `--error-on-warnings` (0 errors, 0 warnings, 0 infos) and sorted keys/imports.

### Git

- NEVER commit or push directly to `main`. Create a new branch and open a PR instead.
- Use conventional commit messages (e.g. `feat:`, `fix:`, `chore:`), enforced by `commitlint`.

### TypeScript

- Keep strict mode clean; never use `any` unless unavoidable.
- In tests, prefer `@ts-expect-error`, a narrower type, or `unknown` over `any` casts.
