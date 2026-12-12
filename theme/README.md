# Mati Mati · shared theme

One look for every Mati Mati project: the main site, the conjugator, Buul, Chinamitl, Epi-Olmec and any new one. It follows the Manual de Identidad Visual v2.0.

| File | What it does |
|---|---|
| `mati-theme.js` | Sets the **palette of the day** and **light/dark** on `<html>` before the page paints, and gives the page `window.MatiTheme` for its theme button. |
| `mati-theme.css` | The brand tokens: colours, the eight colour series, light and dark surfaces, fonts, radii, and the `.mati-logo` monogram. It styles no element, so any project can load it under its own styles. |
| `mati-base.css` | Optional: base type and the main site's components (pills, pill groups, chips, tags, frosted panels, the floating HUD header, the footer card). A new project can use it to look like the main site from the start. |
| `img/` | Favicon, logo monogram and the P11 star pattern. |
| `vite.js` | Plugin for Vite projects in this repository (Chinamitl). |

## Palette of the day

Each day takes one of the manual's eight series, in this order: mati, mar, milpa, jacaranda, fiesta, anil, barro, noche. Everybody sees the same one on a given date, and it changes at the reader's midnight, on every project at once. Preview any series with `?paleta=milpa` on any page.

A part of a page can keep its own series with `data-serie="…"` (a conjugator language page, an article). The light/dark choice is stored under `mati-tema` and shared by every project on the site.

## Colours to use

Use the roles, never raw hex values, so the palette of the day and dark mode just work:

- Page: `--bg`, `--surface` (cards), `--ink` (text), `--muted`, `--line`, `--panel` (frosted), `--shadow`
- Series: `--serie-fondo` (pastel blocks), `--serie-titulo` (headings), `--serie-texto` (small coloured text), `--serie-solido`, `--serie-acento`, `--serie-trazo` (pattern lines)
- Filled buttons: `--boton-bg` with `--boton-texto`
- Ko-fi buttons: `--mati-mostaza` with `--mati-tinta` text, never white
- Type: `--font-titulo` (Fredoka 600/700) and `--font-cuerpo` (Nunito Sans)

## Use it in a new project

Static pages, with the theme copied next to them at build time (as Epi-Olmec and Buul do):

```html
<head>
  <script src="theme/mati-theme.js"></script>
  <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Fredoka:wght@600;700&family=Nunito+Sans:wght@400;700&family=Noto+Sans:wght@400;700&display=swap">
  <link rel="stylesheet" href="theme/mati-theme.css">
  <link rel="stylesheet" href="theme/mati-base.css">   <!-- optional -->
  <link rel="stylesheet" href="css/my-project.css">
</head>
…
<button type="button" onclick="MatiTheme.toggleTheme()">Dark / light</button>
```

A Vite app in this repository:

```js
// vite.config.js
import matiTheme from "../theme/vite.js";
export default defineConfig({ base: "./", plugins: [matiTheme()] });

// src/main.js
import "../../theme/mati-theme.css";
```

`src/main.rs` checks that the series list here matches the site's (`cargo test`).
