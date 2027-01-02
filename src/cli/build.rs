//! Writes the HTML files that GitHub Pages serves, and checks them.

use super::figures;
use crate::{files, load, read, write, Result};
use site::{hash, markdown::escape, Page, Site};
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, path::Path};

/// Marks files that `build` may delete when their page is gone.
const MARK: &str = "<!-- Written by `cargo site build`. Edit content/ instead. -->";

/// Folders that hold something other than finished pages.
const RESERVED: [&str; 10] =
    [".cargo", ".git", "content", "css", "fonts", "images", "media", "pkg", "src", "target"];

const LARGE: u64 = 10 * 1024 * 1024;
/// GitHub refuses files over 100 MB.
const TOO_LARGE: u64 = 100 * 1024 * 1024;

pub fn build() -> Result {
    let site = load(false)?;
    let output = render(&site)?;
    figures::build(&load(true)?, &site)?;
    for (path, text) in &output {
        if fs::read(path).ok().as_deref() != Some(text.as_bytes()) {
            write(path, text)?;
            println!("  wrote {path}");
        }
    }
    for path in leftover_pages(&output) {
        fs::remove_file(&path).map_err(|e| format!("{path}: {e}"))?;
        println!("  deleted {path}, which has no page any more");
        // Only succeeds if the folder is empty now.
        let _ = Path::new(&path).parent().map(fs::remove_dir);
    }
    finish(&site, &output)
}

/// Like `build`, but only looks.
pub fn check() -> Result {
    let site = load(false)?;
    let output = render(&site)?;
    let mut stale: Vec<String> = output
        .iter()
        .filter(|(path, text)| fs::read(path).ok().as_deref() != Some(text.as_bytes()))
        .map(|(path, _)| path.clone())
        .collect();
    stale.extend(leftover_pages(&output));
    if !stale.is_empty() {
        return Err(format!("out of date, run `cargo site build`:\n  {}", stale.join("\n  ")));
    }
    finish(&site, &output)
}

fn finish(site: &Site, output: &BTreeMap<String, String>) -> Result {
    let mut problems = broken_links(output);
    for path in files(Path::new("media")) {
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let mb = size / (1024 * 1024);
        if size >= TOO_LARGE {
            problems.push(format!("{} is {mb} MB; GitHub's limit is 100 MB", path.display()));
        } else if size > LARGE {
            println!("  note: {} is {mb} MB, which is slow on a phone", path.display());
        }
    }
    if read("pkg/source.txt").unwrap_or_default() != super::wasm::source_hash()? {
        problems.push("pkg/ is older than the code in src/: run `cargo site wasm`, then build".into());
    }
    if problems.is_empty() {
        println!("OK: {} pages, {} blog posts.", site.pages.len(), site.posts().len());
        return Ok(());
    }
    Err(format!("{} problem(s):\n  {}", problems.len(), problems.join("\n  ")))
}

/// Every generated file, as path and contents.
fn render(site: &Site) -> Result<BTreeMap<String, String>> {
    let content = serde_json::to_string(site).map_err(|e| e.to_string())?;
    let mut out = BTreeMap::new();
    let mut problems = vec![];
    for page in &site.pages {
        if let Some(top) = page.url.split('/').nth(1).filter(|top| RESERVED.contains(top)) {
            problems.push(format!("{}: pages can't be named `{top}`", page.url));
        }
        let (html, mistakes) = document(site, page);
        problems.extend(mistakes.iter().map(|m| format!("{}: {m}", page.url)));
        out.insert(file_for(&page.url), html);
    }
    if !problems.is_empty() {
        return Err(format!("nothing was written:\n  {}", problems.join("\n  ")));
    }
    for (old, new) in &site.config.redirects {
        if site.page(old).is_some() {
            return Err(format!("content/site.json redirects {old}, but that page exists"));
        }
        out.insert(file_for(old), redirect(&site.config.url, new));
    }
    out.insert("pkg/content.json".into(), content);
    out.insert("feed.xml".into(), feed(site));
    out.insert("sitemap.xml".into(), sitemap(site));
    out.insert(
        "robots.txt".into(),
        format!("User-agent: *\nAllow: /\nSitemap: {}/sitemap.xml\n", site.config.url),
    );
    out.insert(".nojekyll".into(), String::new());
    Ok(out)
}

/// A complete HTML page, and any mistakes found in it.
pub fn document(site: &Site, page: &Page) -> (String, Vec<String>) {
    let body = site.render_body(page, 0);
    let version = |path: &str| hash(&fs::read(path).unwrap_or_default());
    let title = escape(&site.tab_title(page));
    let home = &site.config.url;
    let (css, js, wasm) = (version("css/style.css"), version("pkg/site.js"), version("pkg/site_bg.wasm"));
    let description = match page.description.as_str() {
        "" => String::new(),
        text => format!("<meta name=\"description\" property=\"og:description\" content=\"{}\">\n", escape(text)),
    };
    let about = match page.url.as_str() {
        "/404.html" => "<meta name=\"robots\" content=\"noindex\">\n".to_string(),
        url => format!("<link rel=\"canonical\" href=\"{home}{url}\">\n"),
    };
    // The ?v= parts change with the files, so browsers never mix old and new ones.
    let html = format!(
        "<!doctype html>\n{MARK}\n\
         <html lang=\"en\">\n<head>\n\
         <meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{title}</title>\n{description}{about}\
         <meta property=\"og:title\" content=\"{title}\">\n\
         <meta property=\"og:type\" content=\"website\">\n\
         <link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">\n\
         <link rel=\"alternate\" type=\"application/atom+xml\" title=\"{}\" href=\"/feed.xml\">\n\
         <link rel=\"stylesheet\" href=\"/css/style.css?v={css}\">\n\
         <script type=\"module\">\n\
         import start from \"/pkg/site.js?v={js}\";\n\
         start({{ module_or_path: \"/pkg/site_bg.wasm?v={wasm}\" }});\n\
         </script>\n</head>\n<body>\n{}</body>\n</html>\n",
        escape(&site.config.title),
        body.html,
    );
    (html, body.problems)
}

fn redirect(home: &str, to: &str) -> String {
    let to = escape(to);
    format!(
        "<!doctype html>\n{MARK}\n<html lang=\"en\">\n<meta charset=\"utf-8\">\n\
         <title>Redirecting…</title>\n<link rel=\"canonical\" href=\"{home}{to}\">\n\
         <meta name=\"robots\" content=\"noindex\">\n\
         <meta http-equiv=\"refresh\" content=\"0; url={to}\">\n\
         <p>This page has moved to <a href=\"{to}\">{to}</a>.</p>\n</html>\n"
    )
}

fn feed(site: &Site) -> String {
    let home = &site.config.url;
    let title = escape(&site.config.title);
    let posts = site.posts();
    let time = |date: &Option<String>| format!("{}T00:00:00Z", date.as_deref().unwrap_or("2026-01-01"));
    let entries: String = posts
        .iter()
        .map(|p| {
            format!(
                "  <entry>\n    <title>{}</title>\n    <link href=\"{home}{url}\"/>\n    <id>{home}{url}</id>\n    \
                 <updated>{}</updated>\n    <summary>{}</summary>\n  </entry>\n",
                escape(&p.title),
                time(&p.date),
                escape(&p.description),
                url = p.url,
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n  \
         <title>{title}</title>\n  <link href=\"{home}/\"/>\n  <link rel=\"self\" href=\"{home}/feed.xml\"/>\n  \
         <id>{home}/</id>\n  <updated>{}</updated>\n  <author><name>{title}</name></author>\n{entries}</feed>\n",
        time(&posts.first().and_then(|p| p.date.clone())),
    )
}

fn sitemap(site: &Site) -> String {
    let urls: String = site
        .pages
        .iter()
        .filter(|p| p.url != "/404.html")
        .map(|p| format!("  <url><loc>{}{}</loc></url>\n", site.config.url, p.url))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}</urlset>\n"
    )
}

/// The file GitHub Pages looks for when asked for this address.
fn file_for(url: &str) -> String {
    let path = url.trim_start_matches('/');
    match url.is_empty() || url.ends_with('/') {
        true => format!("{path}index.html"),
        false => path.into(),
    }
}

/// Pages an earlier build wrote that are no longer wanted.
fn leftover_pages(output: &BTreeMap<String, String>) -> Vec<String> {
    let mut found = vec![];
    for entry in fs::read_dir(".").into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if RESERVED.contains(&name.as_str()) {
            continue;
        }
        match entry.path().is_dir() {
            true => found.extend(files(Path::new(&name))),
            false => found.push(name.into()),
        }
    }
    found
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .map(|p| p.to_string_lossy().into_owned())
        .filter(|p| !output.contains_key(p) && read(p).is_ok_and(|text| text.contains(MARK)))
        .collect()
}

/// Links to pages, files or #sections of this site that don't exist.
fn broken_links(output: &BTreeMap<String, String>) -> Vec<String> {
    let html: Vec<(&String, &String)> = output.iter().filter(|(path, _)| path.ends_with(".html")).collect();
    let ids: BTreeMap<&str, BTreeSet<String>> = html
        .iter()
        .map(|(path, html)| (path.as_str(), attributes(html, "id").into_iter().collect()))
        .collect();
    let mut problems = vec![];
    for (from, html) in html {
        for link in attributes(html, "href").into_iter().chain(attributes(html, "src")) {
            let (address, section) = link.split_once('#').unwrap_or((&link, ""));
            let address = address.split('?').next().unwrap_or_default();
            if address.starts_with("//") || address.split('/').next().is_some_and(|s| s.contains(':')) {
                continue; // another site, or mailto:
            }
            if !address.is_empty() && !address.starts_with('/') {
                problems.push(format!("{from}: link `{link}` should start with / or https://"));
                continue;
            }
            let file = if address.is_empty() { from.clone() } else { file_for(address) };
            let folder = Path::new(&file).is_dir();
            if folder || !(output.contains_key(&file) || Path::new(&file).is_file()) {
                let hint = if folder { " (add a / at the end)" } else { "" };
                problems.push(format!("{from}: nothing at `{link}`{hint}"));
            } else if ids.get(file.as_str()).is_some_and(|ids| !section.is_empty() && !ids.contains(section)) {
                problems.push(format!("{from}: no section `#{section}` in {file}"));
            }
        }
    }
    problems
}

/// Values of one attribute in some HTML. Text never holds a raw `<`, so anything between
/// `<` and `>` is a tag.
fn attributes(html: &str, name: &str) -> Vec<String> {
    let start = format!(" {name}=\"");
    html.split('<')
        .filter_map(|s| s.split_once('>')?.0.split_once(&start)?.1.split_once('"'))
        .map(|(value, _)| value.replace("&amp;", "&"))
        .collect()
}
