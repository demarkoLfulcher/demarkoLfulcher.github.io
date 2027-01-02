//! Turns LaTeX figures into SVG files with `latex` and `dvisvgm`.

use crate::{files, write, Result};
use site::{markdown::Figure, Site};
use std::{collections::BTreeSet, fs, path::Path, process::Command};

/// Draws the missing figures of `all` pages (drafts too) and deletes unused ones.
/// The SVGs are committed, so LaTeX is only needed after changing a figure.
pub fn build(all: &Site, published: &Site) -> Result {
    let mut wanted = BTreeSet::new();
    for page in &all.pages {
        for figure in all.render_body(page, 0).figures {
            if let Err(e) = draw(&figure) {
                let message = format!("{}: {e}", page.url);
                if published.page(&page.url).is_some() {
                    return Err(message);
                }
                eprintln!("  draft {message}");
            }
            wanted.insert(file(&figure));
        }
    }
    for path in files(Path::new("media/figures")) {
        if !wanted.contains(path.to_string_lossy().as_ref()) {
            fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn file(figure: &Figure) -> String {
    figure.url.trim_start_matches('/').into()
}

/// Does nothing if the figure has been drawn before.
pub fn draw(figure: &Figure) -> Result {
    let svg = file(figure);
    if Path::new(&svg).is_file() {
        return Ok(());
    }
    let work = Path::new("target/figures").join(Path::new(&svg).file_stem().unwrap());
    write(work.join("figure.tex"), &figure.document)?;
    run(&work, "latex", &["-interaction=nonstopmode", "-halt-on-error", "-no-shell-escape", "figure.tex"])?;
    run(&work, "dvisvgm", &["--no-fonts", "--exact-bbox", "--bbox=2pt", "--output=figure.svg", "figure.dvi"])?;
    let drawing = fs::read(work.join("figure.svg")).map_err(|e| format!("figure.svg: {e}"))?;
    write(&svg, drawing)?;
    println!("  drew {svg}");
    Ok(())
}

fn run(folder: &Path, program: &str, args: &[&str]) -> Result {
    let output = Command::new(program).args(args).current_dir(folder).output().map_err(|e| {
        format!("a figure needs `{program}`, which couldn't be started ({e}). Run this inside `nix develop`.")
    })?;
    if output.status.success() {
        return Ok(());
    }
    // LaTeX marks the error with "!" and shows the line it was on after it.
    let log = String::from_utf8_lossy(&output.stdout);
    let error: Vec<&str> = log.lines().skip_while(|l| !l.starts_with('!')).take(8).collect();
    let error = if error.is_empty() { String::from_utf8_lossy(&output.stderr).into() } else { error.join("\n    ") };
    Err(format!("{program} couldn't draw a figure:\n    {error}"))
}
