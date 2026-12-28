# Mati Mati · sitio principal

The main Mati Mati website: magazine, tools, about, support (Ko-fi) and contact, in Spanish (main language), English and Chinese. Built with the Mati Mati brand (Manual de Identidad Visual v2.0).

Live site: https://nojsun.github.io/matimati/ (English: `/en/`, Chinese: `/zh/`)

## How it works

A small Rust program turns the content into static HTML for GitHub Pages:

| Folder / file | What it holds |
|---|---|
| `content/articles/es/`, `en/`, `zh/` | One Markdown file per article |
| `content/instagram.toml` | Instagram posts shown on the home page, listed by hand |
| `site.toml` | Name, email, Instagram, Ko-fi, projects (home carousel), newsletter and ads |
| `i18n/es.toml`, `en.toml`, `zh.toml` | Every interface text, per language |
| `templates/` | HTML templates (MiniJinja, Jinja-like syntax) |
| `static/` | CSS (brand tokens), JavaScript, images |
| `src/main.rs` | The generator |

It also publishes an RSS feed per language (`/feed.xml`, `/en/feed.xml`, `/zh/feed.xml`; not linked on the pages, kept for the newsletter), plus `sitemap.xml` and `robots.txt`.

## Write an article

1. Create `content/articles/es/mi-articulo.md`. The file name becomes the address (`/revista/mi-articulo/`): lowercase letters, numbers and hyphens only.
2. Start it with this block, then write the text in Markdown:

```markdown
+++
title = "Título del artículo"
description = "Una o dos frases: aparece en la tarjeta, en buscadores y en el RSS."
date = "2026-11-20"
key = "mi-articulo"      # the same key in the en/ and zh/ translations links them
tags = ["Náhuatl", "Palabras"]
serie = "mar"            # optional: mati, mar, milpa, jacaranda, fiesta, anil, barro, noche (default: palette of the day)
# author = "Nombre"      # default: Equipo Mati Mati
# image = "img/articulos/mi-foto.jpg"   # optional, inside static/
# image_alt = "Descripción de la imagen"
# draft = true           # hidden until you remove this line
+++

Texto del artículo…
```

3. Optional: translate it into `content/articles/en/` and `content/articles/zh/` with the same `key`. The language switch then links the versions; without a translation it points to that language's magazine.

Inside the text you can use:

- A word in an indigenous language (brand style): `<span class="lang" lang="nah">Tlasojkamati</span>`
- A highlighted word of the day: `<p class="word"><span class="lang" lang="nah">Tlasojkamati</span> «gracias» en náhuatl</p>`

Words in indigenous languages should be checked with speakers before publishing (Manual §02).

## Instagram posts on the home page

The home page shows the posts listed in `content/instagram.toml`, added by hand (the file explains how). The site never connects to Instagram.

## Look and feel

- **Palette of the day:** each day the site and every project take one of the manual's eight colour series (mati, mar, milpa, jacaranda, fiesta, anil, barro, noche), the same for everyone on that date. Preview one with `?paleta=milpa`.
- **One theme for every project:** `theme/` holds the palette of the day, light/dark and the brand tokens, shared by the main site and all the projects below. Start a new project from it: see [theme/README.md](theme/README.md). One colour family per page (Manual §04): an article with its own `serie` uses it on its own page only; in lists it takes the palette of the day.
- **Light by default.** Dark mode only when chosen with the moon/sun button (remembered). It uses only brand colours: Tinta background, Grafito surfaces, Hueso text and each series' dark solid.
- **HUD style** (as in Chinamitl and the conjugator): a floating header of frosted pill panels, pill buttons with soft shadows, hairline borders and rounded cards (28 / 44 px).
- **Pattern:** P11 Estrella de ocho puntas (`static/img/patron-estrella.svg`), recoloured by the palette. Only in small blocks, never under text (§06).
- **Textile logo:** only on the about page hero, on a plain background (§03). Header and footer use the simple monogram.
- **Home carousel:** the `[[projects]]` in `site.toml`, in order. Each shows its `image`: a low-poly illustration in `static/img/proyectos/` (SVG, 16:10).

## Low-poly illustrations

`tools/lowpoly/` draws them with a tiny 3D renderer (no dependencies): each scene is built from boxes, prisms, cones and faceted spheres in brand colours, shaded by the angle of each facet to the light, and saved as SVG. To change a scene, edit `tools/lowpoly/scenes.mjs` and run:

```bash
node tools/lowpoly/scenes.mjs
```

## Run it locally

You need Rust. Build and serve the site at http://127.0.0.1:3000/matimati/:

```bash
cargo run -- --base matimati --serve
```

Add `--drafts` to also see articles marked `draft = true`. Run the tests with `cargo test`.

## Publishing

Every push to `main` builds the site and publishes it to GitHub Pages (`.github/workflows/pages.yml`).

One-time setup: in the repository, **Settings → Pages → Build and deployment → Source: GitHub Actions**.

## Next steps (already prepared)

- **Newsletter:** the RSS feeds are live. Connect them to MailerLite or Buttondown ("RSS to email") and set `[newsletter]` in `site.toml` to show the sign-up form.
- **Advertising:** needs the site's own domain first (AdSense does not accept `*.github.io`). Then fill `[ads]` in `site.toml`; until then no ad code loads.
- **Own domain:** change `url` in `site.toml` and set the domain in **Settings → Pages → Custom domain**.

## Other Mati Mati projects in this repository

The site's sister projects now live here too, each in its own folder with its full commit history (`git log -- buul/` shows it):

| Folder | Project | Built with |
|---|---|---|
| `buul/` | Buul, the board game, with online play (Firebase) | Rust (rules, bots and interface in WebAssembly with Leptos), a small JavaScript bridge to Firebase |
| `chinamitl/` | Chinamitl, a 3D chinampa explorer | JavaScript (three.js, Vite) |
| `coniugatio/` | Coniugatio, learn indigenous languages and conjugate their verbs | Rust (core, WebAssembly, site generator), JavaScript in the page |
| `corpus/` | Corpus, online dictionaries of indigenous languages (Nahuatl, Yucatec Maya, Wixárika) | Rust (search, WebAssembly, site generator), Python importers, JavaScript in the page |
| `epi-olmec/` | Fonts and an online keyboard for the Epi-Olmec script | Rust (font forge, WebAssembly, site), JavaScript in the page |

Each folder keeps its own README, `Cargo.toml` or `package.json`; build it from inside that folder. They are all published with this site, each under its own address: `/matimati/buul/`, `/matimati/chinamitl/`, `/matimati/conjugator/` (from `coniugatio/`; the old `/matimati/coniugatio/` addresses redirect there), `/matimati/corpus/` and `/matimati/epi-olmec/`. `scripts/build-projects.sh` builds them into `dist/<project>/` after the main site, and `.github/workflows/subprojects.yml` builds and tests them on every pull request.
