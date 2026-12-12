//! Builds the static site into `dist/` and, with `--serve`, serves it at
//! http://127.0.0.1:3000/.
//!
//! ```text
//! cargo run -p buul-site                # build
//! cargo run -p buul-site -- --serve     # build and serve
//! ```
//!
//! The game itself is the `buul-app` crate, compiled to WebAssembly and bound
//! with wasm-bindgen into `dist/pkg/`. All links in the site are relative, so it
//! works under any path (GitHub Pages serves it from /buul/).

use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let serve_it = args.iter().any(|a| a == "--serve");
    let no_wasm = args.iter().any(|a| a == "--no-wasm");

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let out = root.join("dist");
    if let Err(e) = build(&root, &out, !no_wasm) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
    println!("site built in {}", out.display());
    if serve_it {
        let port = args.iter().position(|a| a == "--port").and_then(|i| args.get(i + 1)).and_then(|p| p.parse().ok()).unwrap_or(3000);
        serve(&out, port);
    }
}

fn build(root: &Path, out: &Path, wasm: bool) -> Result<(), String> {
    if out.exists() {
        // Keep pkg/ when the WebAssembly is not rebuilt.
        for entry in fs::read_dir(out).map_err(|e| e.to_string())? {
            let p = entry.map_err(|e| e.to_string())?.path();
            if !wasm && p.ends_with("pkg") {
                continue;
            }
            if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) }.map_err(|e| e.to_string())?;
        }
    }
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    copy_dir(&root.join("static"), out)?;
    // The theme shared by every Mati Mati project (../theme/): palette of the
    // day, light/dark and the brand tokens.
    copy_dir(&root.join("../theme"), &out.join("theme"))?;
    if wasm {
        build_wasm(root, out)?;
    }

    // Cache busting: every asset link gets ?v=<hash of the built files>.
    let mut hasher = DefaultHasher::new();
    for f in walk(out) {
        if f.extension().is_some_and(|e| e != "html") {
            fs::read(&f).unwrap_or_default().hash(&mut hasher);
        }
    }
    let version = format!("{:x}", hasher.finish() & 0xffff_ffff);
    for f in walk(out) {
        if f.extension().is_some_and(|e| e == "html" || e == "js" || e == "css") {
            let text = fs::read_to_string(&f).map_err(|e| e.to_string())?;
            if text.contains("{{v}}") {
                fs::write(&f, text.replace("{{v}}", &version)).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walk(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let p = entry.map_err(|e| e.to_string())?.path();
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
        // Shown by ?debug, to tell which build a phone loaded.
        .env("BUUL_BUILD_TIME", build_time())
        .args(["build", "-p", "buul-app", "--release", "--target", "wasm32-unknown-unknown"])
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("building the WebAssembly failed. Run: rustup target add wasm32-unknown-unknown".into());
    }
    let wasm = root.join("target/wasm32-unknown-unknown/release/buul_app.wasm");
    let status = Command::new("wasm-bindgen")
        .args(["--target", "web", "--no-typescript", "--out-dir"])
        .arg(out.join("pkg"))
        .arg(&wasm)
        .status()
        .map_err(|_| "wasm-bindgen was not found. Install it with: cargo install wasm-bindgen-cli --version 0.2.100 --locked".to_string())?;
    if !status.success() {
        return Err("wasm-bindgen failed".into());
    }
    Ok(())
}

/// The build's date and time (UTC), worked out without a date crate.
fn build_time() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (days, rest) = ((secs / 86_400) as i64, secs % 86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year}-{month:02}-{day:02} {:02}:{:02} UTC", rest / 3600, rest % 3600 / 60)
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ttf" => "font/ttf",
        "wav" => "audio/wav",
        _ => "application/octet-stream",
    }
}

fn serve(dir: &Path, port: u16) {
    let server = tiny_http::Server::http(("127.0.0.1", port)).expect("could not bind port");
    println!("Buul → http://127.0.0.1:{port}/");
    for request in server.incoming_requests() {
        let url = request.url().split(['?', '#']).next().unwrap_or("/").to_string();
        let safe = !url.split('/').any(|seg| seg == "..");
        let mut path = dir.join(url.trim_start_matches('/'));
        if path.is_dir() {
            path = path.join("index.html");
        }
        let (status, file) = if safe && path.is_file() { (200, path) } else { (404, dir.join("index.html")) };
        let body = fs::read(&file).unwrap_or_default();
        let header = tiny_http::Header::from_bytes("Content-Type", content_type(&file)).unwrap();
        let _ = request.respond(tiny_http::Response::from_data(body).with_status_code(status).with_header(header));
    }
}
