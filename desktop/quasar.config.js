import { NuxtIconBundle } from "@nuxt/icon/vite";
import { iconNames } from "./scripts/generate-icons.mjs";
import { defineConfig } from "#q-app/wrappers";
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";

function gitInfo() {
  try {
    const line = execSync("git log -1 --format=%h§%cs§%s")
      .toString()
      .replace(/\r?\n$/, "");
    const [hash, date, ...rest] = line.split("§");
    return { hash: hash || "local", date: date || "", subject: rest.join("§") };
  } catch {
    return { hash: "local", date: "", subject: "" };
  }
}

export default defineConfig((ctx) => {
  const commit = gitInfo();

  return {
    boot: ["native", "auth", "icons"],

    css: ["tailwind.css"],

    extras: ["roboto-font", "material-icons"],

    build: {
      target: {
        browser: ["es2022", "edge111", "firefox115", "chrome115", "safari15"],
        node: "node20",
      },
      typescript: {
        strict: true,
        vueShim: true,
      },
      vueRouterMode: "hash",
      distDir: "dist/spa",
      alias: {
        "@": fileURLToPath(new URL("./src", import.meta.url)),
      },
      extendViteConf(cfg) {
        cfg.resolve ??= {};
        cfg.resolve.dedupe = [...new Set([...(cfg.resolve.dedupe ?? []), "vue", "pinia", "vue-router"])];
        cfg.define = {
          ...(cfg.define ?? {}),
          __APP_COMMIT__: JSON.stringify(commit.hash),
          __APP_COMMIT_DATE__: JSON.stringify(commit.date),
        };
        cfg.plugins = cfg.plugins ?? [];
        // Watch templates and TS catalogs during HMR. In production, require
        // every explicit icon to resolve locally or fail the build.
        cfg.plugins.push(NuxtIconBundle({
          icons: iconNames(),
          scan: ctx.dev ? { globInclude: ["src/**/*.{vue,ts,js}"] } : false,
        }));
        cfg.plugins.push({
          name: "app-version-endpoint",
          configureServer(server) {
            server.middlewares.use("/__app-version", (_req, res) => {
              const info = gitInfo();
              res.setHeader("Content-Type", "application/json; charset=utf-8");
              res.setHeader("Cache-Control", "no-store");
              res.end(JSON.stringify(info));
            });
          },
        });
      },
    },

    devServer: {
      port: 9000,
      open: false,
    },

    framework: {
      config: {
        dark: true,
      },
      plugins: ["Notify", "Loading", "Dialog"],
    },

    animations: [],

    ssr: false,
  };
});
