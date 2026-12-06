import { build } from "esbuild";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

const here = (path) => fileURLToPath(new URL(path, import.meta.url));

mkdirSync(here("dist"), { recursive: true });

await build({
  entryPoints: [here("src/main.jsx")],
  outfile: here("dist/app.js"),
  bundle: true,
  minify: true,
  format: "iife",
  target: ["es2020"],
  jsx: "automatic",
  legalComments: "none",
  define: { "process.env.NODE_ENV": '"production"' },
});

execFileSync(
  process.execPath,
  [
    here("node_modules/@tailwindcss/cli/dist/index.mjs"),
    "--input", here("src/styles.css"),
    "--output", here("dist/app.css"),
    "--minify",
  ],
  { stdio: "inherit" },
);

copyFileSync(here("src/index.html"), here("dist/index.html"));
