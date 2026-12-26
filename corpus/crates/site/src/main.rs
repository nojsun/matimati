//! Builds Corpus into `dist/` as plain static files:
//!
//! ```text
//! dist/index.html                the languages of Corpus
//! dist/nahuatl/index.html        the dictionary: search and browse
//! dist/nahuatl/acerca/           the language, the spelling and the dialects
//! dist/nahuatl/<word>/           one page per word
//! dist/nahuatl/index.json        what the search needs, loaded by the page
//! dist/en/...                    the same pages in English
//! dist/static, theme, pkg        css, js, shared theme, WebAssembly
//! ```
//!
//! Usage:
//!   cargo run -p corpus-site                          build with base "/"
//!   cargo run -p corpus-site -- --serve               build and serve on :3000
//!   cargo run -p corpus-site -- --base matimati/corpus --out ../dist/corpus
//!       as published. Write the base without a leading slash: Git Bash on
//!       Windows rewrites "/x" into a Windows path.
//!   --no-wasm keeps the WebAssembly of the last build.

mod pages;

use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    process::Command,
};

use corpus_core::{entry, search::Row};
use pages::{Dictionary, Locale, Site};

struct Options {
    base: String,
    out: PathBuf,
    wasm: bool,
    serve: Option<u16>,
}

fn parse_args(root: &Path) -> Options {
    let mut opts = Options { base: "/".into(), out: root.join("dist"), wasm: true, serve: None };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--base" => {
                let base = args.next().expect("--base needs a value, e.g. matimati/corpus");
                opts.base = match base.trim_matches('/') {
                    "" => "/".into(),
                    b => format!("/{b}/"),
                };
            }
            "--out" => opts.out = PathBuf::from(args.next().expect("--out needs a directory")),
            "--no-wasm" => opts.wasm = false,
            "--serve" => opts.serve = opts.serve.or(Some(3000)),
            "--port" => opts.serve = Some(args.next().and_then(|p| p.parse().ok()).expect("--port needs a number")),
            other => panic!("unknown argument: {other}"),
        }
    }
    opts
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let opts = parse_args(&root);
    match build(&root, &opts) {
        Ok(words) => println!("Corpus: {words} words, built in {}", opts.out.display()),
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
    if let Some(port) = opts.serve {
        serve(&opts.out, &opts.base, port);
    }
}

fn read_json(path: &Path) -> Result<serde_json::Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn build(root: &Path, opts: &Options) -> Result<usize, String> {
    let out = &opts.out;
    if out.exists() {
        for item in fs::read_dir(out).map_err(|e| e.to_string())? {
            let p = item.map_err(|e| e.to_string())?.path();
            if !opts.wasm && p.ends_with("pkg") {
                continue;
            }
            if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) }.map_err(|e| e.to_string())?;
        }
    }
    copy_dir(&root.join("static"), &out.join("static"))?;
    copy_dir(&root.join("../theme"), &out.join("theme"))?;
    if opts.wasm {
        build_wasm(root, out)?;
    }

    // One folder per language in data/; Nahuatl is the first.
    let mut words = 0;
    for slug in ["nahuatl"] {
        let folder = root.join("data").join(slug);
        let mut files: Vec<PathBuf> =
            fs::read_dir(folder.join("entries")).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).collect();
        files.sort();
        let mut entries = Vec::new();
        for f in files.iter().filter(|f| f.extension().is_some_and(|e| e == "jsonl")) {
            let text = fs::read_to_string(f).map_err(|e| e.to_string())?;
            entries.extend(entry::parse(&text).map_err(|e| format!("{}: {e}", f.display()))?);
        }
        let dictionary = Dictionary::new(
            slug,
            entries,
            read_json(&folder.join("language.json"))?,
            read_json(&folder.join("sources.json"))?,
            read_json(&folder.join("about.json"))?,
            &root.join("../coniugatio/data/languages"),
        )?;

        let rows: Vec<Row> = dictionary.entries.iter().map(Row::from).collect();
        let index = serde_json::to_string(&rows).map_err(|e| e.to_string())?;
        write(&out.join(slug).join("index.json"), &index)?;

        let site = Site { base: opts.base.clone(), version: version(out) };
        for locale in [Locale::Es, Locale::En] {
            let dir = out.join(locale.folder());
            write(&dir.join("index.html"), &site.home(locale, &[&dictionary]))?;
            write(&dir.join(slug).join("index.html"), &site.dictionary(locale, &dictionary))?;
            write(&dir.join(slug).join(pages::ABOUT).join("index.html"), &site.about(locale, &dictionary))?;
            for e in &dictionary.entries {
                write(&dir.join(slug).join(&e.id).join("index.html"), &site.word(locale, &dictionary, e))?;
            }
        }
        words += dictionary.entries.len();
    }
    Ok(words)
}

/// Changes with the css, the js, the WebAssembly and the data, so browsers
/// never mix files of two builds.
fn version(out: &Path) -> String {
    fn walk(dir: &Path, hasher: &mut DefaultHasher) {
        let mut items: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
        items.sort();
        for p in items {
            if p.is_dir() {
                walk(&p, hasher);
            } else {
                fs::read(&p).unwrap_or_default().hash(hasher);
            }
        }
    }
    let mut hasher = DefaultHasher::new();
    walk(out, &mut hasher);
    format!("{:x}", hasher.finish() & 0xffff_ffff)
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for item in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let p = item.map_err(|e| e.to_string())?.path();
        let dest = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir(&p, &dest)?;
        } else {
            fs::copy(&p, &dest).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }
    Ok(())
}

fn build_wasm(root: &Path, out: &Path) -> Result<(), String> {
    let status = Command::new("cargo")
        .current_dir(root)
        .args(["build", "-p", "corpus-wasm", "--release", "--target", "wasm32-unknown-unknown"])
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("building the WebAssembly failed. Run: rustup target add wasm32-unknown-unknown".into());
    }
    let status = Command::new("wasm-bindgen")
        .args(["--target", "web", "--no-typescript", "--out-dir"])
        .arg(out.join("pkg"))
        .arg(root.join("target/wasm32-unknown-unknown/release/corpus_wasm.wasm"))
        .status()
        .map_err(|_| "wasm-bindgen was not found. Install it with: cargo install wasm-bindgen-cli --version 0.2.100 --locked".to_string())?;
    if !status.success() {
        return Err("wasm-bindgen failed".into());
    }
    Ok(())
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

fn serve(dir: &Path, base: &str, port: u16) {
    let server = tiny_http::Server::http(("127.0.0.1", port)).expect("could not bind port");
    println!("Corpus → http://127.0.0.1:{port}{base}nahuatl/");
    for request in server.incoming_requests() {
        let url = request.url().split(['?', '#']).next().unwrap_or("/").to_string();
        let inside = url.strip_prefix(base).filter(|p| !p.split('/').any(|s| s == ".."));
        let mut path = dir.join(inside.unwrap_or("404"));
        if path.is_dir() {
            path = path.join("index.html");
        }
        let response = match fs::read(&path) {
            Ok(body) => tiny_http::Response::from_data(body)
                .with_header(tiny_http::Header::from_bytes("Content-Type", content_type(&path)).unwrap()),
            Err(_) => tiny_http::Response::from_data("404".as_bytes()).with_status_code(404),
        };
        let _ = request.respond(response);
    }
}
