//! Starts new posts and pages, and brings in media files.

use crate::{page_url, write, Result};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, path::Path, process::Command};

/// Files up to this size are copied as they are.
const SMALL: u64 = 10 * 1024 * 1024;

pub fn new_post(title: &str) -> Result {
    let date = today();
    create(
        &format!("posts/{}", slug(title)?),
        &format!("---\ntitle: {title}\ndescription: One sentence for the blog list.\ndate: {date}\ndraft: true\n---\n\nStart writing here.\n"),
    )
}

pub fn new_page(title: &str, path: &str) -> Result {
    create(
        path.trim_matches('/'),
        &format!("---\ntitle: {title}\ndescription: One sentence for search engines.\ndraft: true\n---\n\n# {title}\n\nStart writing here.\n"),
    )
}

fn create(name: &str, text: &str) -> Result {
    let file = format!("content/{name}.md");
    if Path::new(&file).exists() {
        return Err(format!("{file} already exists"));
    }
    write(&file, text)?;
    println!("Created {file}");
    println!("Preview it with `cargo site serve`, at http://localhost:8000{}", page_url(name));
    println!("To publish it, delete its `draft: true` line, run `cargo site build`, commit and push.");
    Ok(())
}

/// `My First Post!` to `my-first-post`.
pub fn slug(title: &str) -> Result<String> {
    let words: Vec<String> = title
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(Into::into)
        .collect();
    match words.is_empty() {
        true => Err(format!("`{title}` has no letters or digits to make an address from")),
        false => Ok(words.join("-")),
    }
}

/// Today as `YYYY-MM-DD` (UTC), by Howard Hinnant's civil-from-days method.
fn today() -> String {
    let days = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86400);
    let z = days + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Copies pictures and GIFs. Converts videos to H.264, because every browser plays that and
/// the files simulation tools write often only play on the computer that made them.
pub fn add_media(file: &str, name: Option<&str>) -> Result {
    // `cargo site` runs from the repository root, so find the file from where the user was.
    let source = std::env::var_os("PWD").map_or_else(|| file.into(), |pwd| Path::new(&pwd).join(file));
    let size = fs::metadata(&source).map_err(|e| format!("{}: {e}", source.display()))?.len();
    let extension = source.extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    let stem = source.file_stem().unwrap_or_default().to_string_lossy();
    let name = slug(name.unwrap_or(&stem))?;
    let picture = matches!(extension.as_str(), "gif" | "png" | "jpg" | "jpeg" | "svg" | "webp");
    if picture && extension != "gif" && size > SMALL {
        return Err(format!("{file} is {} MB; make it smaller first", size / 1024 / 1024));
    }
    // A big GIF becomes a much smaller video that plays the same way.
    let copy = picture && size <= SMALL;
    let target = format!("media/{name}.{}", if copy { &extension } else { "mp4" });
    if Path::new(&target).exists() {
        return Err(format!("{target} already exists; give another name after the file"));
    }
    fs::create_dir_all("media").map_err(|e| e.to_string())?;
    if copy {
        fs::copy(&source, &target).map_err(|e| format!("{target}: {e}"))?;
    } else {
        convert(&source, &target)?;
    }
    let size = fs::metadata(&target).map_err(|e| e.to_string())?.len();
    let looping = if extension == "gif" && !copy { "#loop" } else { "" };
    println!("Added {target} ({} KB). Put this on a page:\n", size.div_ceil(1024));
    println!("![Describe what it shows](/{target}{looping} \"Caption\")\n");
    if !copy && looping.is_empty() {
        println!("For a clip that plays by itself and repeats, like a GIF, write /{target}#loop");
    }
    Ok(())
}

fn convert(source: &Path, target: &str) -> Result {
    let output = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-nostdin", "-i"])
        .arg(source)
        // At most 1280 wide, even dimensions (H.264 needs them), and no metadata such as location.
        .args(["-vf", "scale=trunc(min(1280\\,iw)/2)*2:-2", "-c:v", "libx264", "-crf", "23"])
        .args(["-preset", "slow", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k"])
        .args(["-map_metadata", "-1", "-movflags", "+faststart", target])
        .output()
        .map_err(|e| format!("videos need `ffmpeg`, which couldn't be started ({e}). Run this inside `nix develop`."))?;
    if output.status.success() {
        return Ok(());
    }
    let _ = fs::remove_file(target);
    Err(format!("ffmpeg couldn't convert it:\n{}", String::from_utf8_lossy(&output.stderr)))
}
