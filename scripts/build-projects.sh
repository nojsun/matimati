#!/usr/bin/env bash
# Builds the sister projects into dist/<project>/, next to the main site.
# Run it after the main site's build (which empties dist/), from the repository root:
#
#   cargo run --release -- --base matimati
#   scripts/build-projects.sh matimati
#
# The argument is the address the whole site is served under (GitHub Pages: the
# repository name). Needs Rust with the wasm32-unknown-unknown target,
# wasm-bindgen-cli 0.2.100 and Node.js (for Chinamitl).
set -euo pipefail
base="${1:-}"
root="$(cd "$(dirname "$0")/.." && pwd)"
dist="$root/dist"
mkdir -p "$dist"

# Coniugatio (the conjugator) writes absolute links, so it needs the full
# address. It is served at /conjugator/; its old address, /coniugatio/, keeps
# a page at every old path that sends the reader on, query and #part included.
(cd "$root/coniugatio" && cargo run -p coniugatio-site --release -- --base "${base:+$base/}conjugator" --out "$dist/conjugator")
rm -rf "$dist/coniugatio"
(cd "$dist/conjugator" && find . -name '*.html' ! -name 404.html) | while read -r page; do
  rel="${page#./}"; rel="${rel%index.html}"
  target="/${base:+$base/}conjugator/$rel"
  mkdir -p "$dist/coniugatio/$(dirname "$page")"
  cat > "$dist/coniugatio/$page" <<EOF
<!doctype html>
<meta charset="utf-8">
<title>Mati Mati · Conjugador</title>
<meta name="robots" content="noindex">
<link rel="canonical" href="$target">
<script>location.replace("$target" + location.search + location.hash)</script>
<meta http-equiv="refresh" content="0; url=$target">
<p><a href="$target">Mati Mati · Conjugador</a></p>
EOF
done

# Corpus (the dictionaries) writes absolute links too.
(cd "$root/corpus" && cargo run -p corpus-site --release -- --base "${base:+$base/}corpus" --out "$dist/corpus")

# Epi-Olmec uses relative links: build the fonts, then the site, then copy it in.
(cd "$root/epi-olmec" && cargo run -p epi-olmec-forge --release && cargo run -p epi-olmec-site --release)
rm -rf "$dist/epi-olmec" && cp -r "$root/epi-olmec/dist" "$dist/epi-olmec"

# Buul (Rust and WebAssembly) uses relative links too.
(cd "$root/buul" && cargo run -p buul-site --release)
rm -rf "$dist/buul" && cp -r "$root/buul/dist" "$dist/buul"

# Chinamitl is a Vite app with relative asset paths.
(cd "$root/chinamitl" && npm ci && npm run build)
rm -rf "$dist/chinamitl" && cp -r "$root/chinamitl/dist" "$dist/chinamitl"
