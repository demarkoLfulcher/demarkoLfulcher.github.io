//! A small web server for previewing. Only this computer can reach it.

use super::{build, figures};
use crate::{load, Result};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::{fs::File, path::PathBuf, thread};

type ByteRange = (Option<u64>, Option<u64>);

const HTML: &str = "text/html; charset=utf-8";

pub fn serve(port: &str) -> Result {
    let port: u16 = port.parse().map_err(|_| format!("`{port}` is not a port number"))?;
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("port {port}: {e}"))?;
    println!("http://localhost:{port}  Refresh the page to see your changes. Ctrl+C stops.");
    for stream in listener.incoming().flatten() {
        // An error here means the browser hung up, as it does when you skip through a video.
        thread::spawn(move || answer(stream));
    }
    Ok(())
}

fn answer(mut stream: TcpStream) -> std::io::Result<()> {
    let mut lines = BufReader::new(stream.try_clone()?).lines();
    let request = lines.next().transpose()?.unwrap_or_default();
    let mut range = None;
    for line in lines {
        let line = line?.to_ascii_lowercase();
        if line.is_empty() {
            break;
        }
        if let Some(value) = line.strip_prefix("range: bytes=") {
            range = value.split_once('-').map(|(a, b)| (a.parse().ok(), b.parse().ok()));
        }
    }
    let url = request.split(' ').nth(1).unwrap_or("/");
    let path = decode(url.split(['?', '#']).next().unwrap_or("/"));
    if let Some((kind, body)) = page(&path) {
        return send_text(stream, "200 OK", kind, &body);
    }
    match static_file(&path) {
        Some(file) => send_file(&mut stream, file, range),
        None => {
            let body = page("/404.html").map(|(_, html)| html).unwrap_or_default();
            send_text(stream, "404 Not Found", HTML, &body)
        }
    }
}

/// Pages and their data, made fresh from `content/` on every request.
fn page(path: &str) -> Option<(&'static str, String)> {
    let site = match load(true) {
        Ok(site) => site,
        Err(e) => return Some(("text/plain; charset=utf-8", e)),
    };
    if path == "/pkg/content.json" {
        return Some(("application/json", serde_json::to_string(&site).ok()?));
    }
    let page = site.page(path)?;
    for figure in site.render_body(page, 0).figures {
        if let Err(e) = figures::draw(&figure) {
            eprintln!("{path}: {e}");
        }
    }
    let (html, problems) = build::document(&site, page);
    problems.iter().for_each(|p| eprintln!("{path}: {p}"));
    Some((HTML, html))
}

fn static_file(path: &str) -> Option<PathBuf> {
    let hidden = path.split('/').any(|part| part.starts_with('.'));
    let file = PathBuf::from(path.trim_start_matches('/'));
    let file = if path.ends_with('/') { file.join("index.html") } else { file };
    (!hidden && !path.contains('\\') && file.is_relative() && file.is_file()).then_some(file)
}

fn send_text(mut stream: TcpStream, status: &str, kind: &str, body: &str) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn send_file(stream: &mut TcpStream, path: PathBuf, range: Option<ByteRange>) -> std::io::Result<()> {
    let kind = match path.extension().and_then(|e| e.to_str()).unwrap_or_default() {
        "html" => HTML,
        "css" => "text/css",
        "js" => "text/javascript",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "xml" => "application/xml",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "woff2" => "font/woff2",
        "pdf" => "application/pdf",
        _ => "text/plain; charset=utf-8",
    };
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    // Browsers ask for parts of a video so that you can skip through it.
    let part = match range {
        Some((Some(a), b)) if a < size => Some((a, b.map_or(size, |b| b.saturating_add(1).clamp(a, size)))),
        Some((None, Some(last))) => Some((size.saturating_sub(last), size)),
        _ => None,
    };
    let (start, end) = part.unwrap_or((0, size));
    let status = if part.is_some() { "206 Partial Content" } else { "200 OK" };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\n\
         Cache-Control: no-cache\r\nConnection: close\r\n",
        end - start
    )?;
    if part.is_some() {
        write!(stream, "Content-Range: bytes {start}-{}/{size}\r\n", end.saturating_sub(1))?;
    }
    stream.write_all(b"\r\n")?;
    file.seek(SeekFrom::Start(start))?;
    std::io::copy(&mut file.take(end - start), stream)?;
    Ok(())
}

/// `%20` to a space, and so on.
fn decode(url: &str) -> String {
    let mut out = vec![];
    let mut rest = url.as_bytes();
    while let [first, tail @ ..] = rest {
        let hex = tail.get(..2).and_then(|h| std::str::from_utf8(h).ok());
        match hex.and_then(|h| u8::from_str_radix(h, 16).ok()).filter(|_| *first == b'%') {
            Some(value) => {
                out.push(value);
                rest = &tail[2..];
            }
            None => {
                out.push(*first);
                rest = tail;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
