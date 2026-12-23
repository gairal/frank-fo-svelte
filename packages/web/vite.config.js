/// <reference types="vitest/config" />
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { svelteTesting } from "@testing-library/svelte/vite";
import { defineConfig } from "vite";
import { VitePWA } from "vite-plugin-pwa";

import pkg from "./package.json" with { type: "json" };

// biome-ignore lint/style/noDefaultExport: exception
export default defineConfig({
  define: {
    "import.meta.env.VITE_APP_VERSION": JSON.stringify(pkg.version),
  },
  plugins: [
    tailwindcss(),
    svelte({
      onwarn: (warning, handler) => {
        if (warning.code === "css_unused_selector") {
          return;
        }

        handler(warning);
      },
    }),
    svelteTesting(),
    VitePWA({
      devOptions: { enabled: process.env.NODE_ENV !== "production" },
      includeAssets: [
        "favicon.svg",
        "robots.txt",
        "apple-touch-icon.png",
        "img/*.jpg",
        "img/*.png",
      ],
      manifest: {
        // biome-ignore lint/style/useNamingConvention: exception
        background_color: "#fff",
        description:
          "Frank Gairal online C.V. looking for a position full-stack engineer in Paris",
        display: "standalone",
        icons: [
          {
            sizes: "192x192",
            src: "/pwa-192x192.png",
            type: "image/png",
          },
          {
            sizes: "512x512",
            src: "/pwa-512x512.png",
            type: "image/png",
          },
          {
            purpose: "any maskable",
            sizes: "512x512",
            src: "/pwa-512x512.png",
            type: "image/png",
          },
        ],
        // biome-ignore lint/style/useNamingConvention: exception
        manifest_version: 2,
        name: "Frank Gairal",
        // biome-ignore lint/style/useNamingConvention: exception
        short_name: "frank g.",
        // biome-ignore lint/style/useNamingConvention: exception
        start_url: "https://frank.gairal.com/",
        // biome-ignore lint/style/useNamingConvention: exception
        theme_color: "#581c87",
        version: pkg.version,
      },
    }),
  ],
  test: {
    coverage: {
      exclude: [
        "src/**/*.d.ts",
        "src/**/*.css",
        "src/**/*.scss",
        "src/main.ts",
      ],
      include: ["src/**"],
      reporter: ["text", "html", "json-summary", "json", "lcov"],
      reportOnFailure: true,
      thresholds: {
        branches: 80,
        functions: 80,
        lines: 90,
        statements: 80,
      },
    },
    environment: "jsdom",
    include: ["src/**/*.test.ts"],
    setupFiles: ["./test/setup.ts"],
  },
});
