// Vite plugin for Mati Mati projects inside this repository (buul/, chinamitl/…).
// It puts mati-theme.js inline at the top of <head>, so the palette of the day
// and the light/dark choice are set before the first paint, and lets the dev
// server read this folder. Import the stylesheets from the app's entry:
//   import "../../theme/mati-theme.css";
//
// vite.config.js:
//   import matiTheme from "../theme/vite.js";
//   export default defineConfig({ plugins: [matiTheme()] });
import { readFileSync } from "node:fs";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));

export default function matiTheme() {
  return {
    name: "mati-theme",
    config: () => ({ server: { fs: { allow: [dirname(here)] } } }),
    transformIndexHtml: () => [
      {
        tag: "script",
        // "</" would end the inline script early.
        children: readFileSync(`${here}/mati-theme.js`, "utf8").replaceAll("</", "<\\/"),
        injectTo: "head-prepend",
      },
    ],
  };
}
