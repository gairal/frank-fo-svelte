// biome-ignore lint/style/noDefaultExport: required by lint-staged
export default {
  "*.{js,cjs,json,jsonc,ts,svelte,css,scss,md}": (filenames) =>
    `bun run lint:fix --no-errors-on-unmatched ${filenames.join(" ")}`,
  "*.{ts,svelte}": () => ["bun run typecheck", "bun run check"],
};
