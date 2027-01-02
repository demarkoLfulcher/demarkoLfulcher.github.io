//! `cargo site`: the command-line side of the website. See README.md.

mod cli {
    pub mod add;
    pub mod build;
    pub mod figures;
    pub mod serve;
    pub mod wasm;
}

use cli::{add, build, serve, wasm};
use site::{Config, Page, Site};
use std::{fs, path::Path, process::ExitCode};

type Result<T = ()> = std::result::Result<T, String>;

const HELP: &str = "\
cargo site build                       write the HTML files from content/, then check them
cargo site check                       check links, media and that everything is up to date
cargo site serve [port]                preview at http://localhost:8000, drafts included
cargo site new-post \"Title\"            start a blog post
cargo site new-page \"Title\" [path]     start a page
cargo site add-media <file> [name]     add a video, GIF or picture to media/
cargo site wasm                        rebuild pkg/ after changing the code in src/";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // `cargo site` works from any folder in the repository.
    let result = std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))
        .map_err(|e| e.to_string())
        .and_then(|()| match args[..] {
            ["build"] => build::build(),
            ["check"] => build::check(),
            ["serve"] => serve::serve("8000"),
            ["serve", port] => serve::serve(port),
            ["new-post", title] => add::new_post(title),
            ["new-page", title] => add::new_page(title, &add::slug(title)?),
            ["new-page", title, path] => add::new_page(title, path),
            ["add-media", file] => add::add_media(file, None),
            ["add-media", file, name] => add::add_media(file, Some(name)),
            ["wasm"] => wasm::wasm(),
            _ => Err(HELP.into()),
        });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn read(path: impl AsRef<Path>) -> Result<String> {
    let path = path.as_ref();
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes a file, creating its folder.
fn write(path: impl AsRef<Path>, data: impl AsRef<[u8]>) -> Result {
    let path = path.as_ref();
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

/// Every file below a folder, in a stable order.
fn files(folder: &Path) -> Vec<std::path::PathBuf> {
    let mut found = vec![];
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        match path.is_dir() {
            true => found.extend(files(&path)),
            false => found.push(path),
        }
    }
    found.sort();
    found
}

/// Reads `content/`.
fn load(drafts: bool) -> Result<Site> {
    let config: Config =
        serde_json::from_str(&read("content/site.json")?).map_err(|e| format!("content/site.json: {e}"))?;
    let facts = read("content/facts.txt")?
        .lines()
        .filter_map(|l| l.split_once(": "))
        .map(|(label, value)| (label.trim().into(), value.trim().into()))
        .collect();
    let mut pages = vec![];
    let content = Path::new("content");
    for path in files(content) {
        if path.extension().is_some_and(|e| e == "md") {
            let name = path.strip_prefix(content).unwrap().with_extension("");
            let url = page_url(&name.to_string_lossy());
            let page = Page::parse(&url, &read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
            if drafts || !page.draft {
                pages.push(page);
            }
        }
    }
    Ok(Site { config, facts, pages })
}

/// `index` is `/`, `cv` is `/cv/`, `projects/index` is `/projects/`, `404` is `/404.html`.
fn page_url(name: &str) -> String {
    match name {
        "index" => "/".into(),
        "404" => "/404.html".into(),
        _ => format!("/{}/", name.strip_suffix("/index").unwrap_or(name)),
    }
}
