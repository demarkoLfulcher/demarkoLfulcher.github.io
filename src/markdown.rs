//! Markdown to HTML, plus the three things plain Markdown can't do:
//! LaTeX math, LaTeX figures, and video.

use pulldown_cmark::{html, CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};
use pulldown_latex::{config::DisplayMode, push_mathml, RenderConfig, Storage};

pub struct Rendered {
    pub html: String,
    /// LaTeX figures the page shows. The command-line tool compiles these to SVG.
    pub figures: Vec<Figure>,
    /// Mistakes in the page, such as LaTeX that doesn't parse.
    pub problems: Vec<String>,
}

/// A ```` ```tikz ```` block.
pub struct Figure {
    /// Complete LaTeX document.
    pub document: String,
    /// Where the page expects the SVG.
    pub url: String,
}

impl Figure {
    /// `source` is either a whole document or just what goes between `\begin{document}`
    /// and `\end{document}`. In the second case, `\use...` lines at the top (packages and
    /// TikZ libraries) are moved to the preamble.
    pub fn new(source: &str) -> Figure {
        let document = if source.contains("\\documentclass") {
            source.to_string()
        } else {
            let is_setup = |l: &&str| l.trim().is_empty() || l.trim_start().starts_with("\\use");
            let setup: Vec<&str> = source.lines().take_while(is_setup).collect();
            let body: Vec<&str> = source.lines().skip(setup.len()).collect();
            format!(
                "\\documentclass[12pt]{{standalone}}\n\
                 \\def\\pgfsysdriver{{pgfsys-dvisvgm.def}}\n\
                 \\usepackage{{amsmath,amssymb,tikz,tikz-cd,pgfplots}}\n\
                 \\usetikzlibrary{{arrows.meta,automata,calc,positioning,shapes}}\n\
                 \\pgfplotsset{{compat=1.18}}\n\
                 {}\n\\begin{{document}}\n{}\n\\end{{document}}\n",
                setup.join("\n"),
                body.join("\n")
            )
        };
        let url = format!("/media/figures/{}.svg", crate::hash(document.as_bytes()));
        Figure { document, url }
    }
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn render(text: &str) -> Rendered {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_MATH;
    let events: Vec<Event> = Parser::new_ext(text, options).collect();
    let mut out = Rendered { html: String::new(), figures: vec![], problems: vec![] };
    let mut done: Vec<Event> = Vec::with_capacity(events.len());

    let mut i = 0;
    while i < events.len() {
        match &events[i] {
            // A paragraph of nothing but images and videos becomes figures.
            Event::Start(Tag::Paragraph) => match only_media(&events[i + 1..]) {
                Some(len) => {
                    let mut j = i + 1;
                    while j < i + 1 + len {
                        if let Event::Start(Tag::Image { dest_url, title, .. }) = &events[j] {
                            let (alt, used) = alt_text(&events[j + 1..]);
                            done.push(raw(figure(&media(dest_url, &alt), title)));
                            j += used;
                        }
                        j += 1;
                    }
                    i = j;
                }
                None => done.push(events[i].clone()),
            },
            // An image in the middle of a sentence or a table.
            Event::Start(Tag::Image { dest_url, .. }) => {
                let (alt, used) = alt_text(&events[i + 1..]);
                done.push(Event::InlineHtml(media(dest_url, &alt).into()));
                i += used;
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if info.split_whitespace().next() == Some("tikz") =>
            {
                let caption = info.trim().strip_prefix("tikz").unwrap_or_default().trim();
                let mut source = String::new();
                i += 1;
                while let Event::Text(t) = &events[i] {
                    source.push_str(t);
                    i += 1;
                }
                if caption.is_empty() {
                    out.problems.push("a tikz figure has no caption: write it after ```tikz".into());
                }
                let fig = Figure::new(&source);
                done.push(raw(figure(&media(&fig.url, caption), caption)));
                out.figures.push(fig);
            }
            Event::InlineMath(tex) => {
                let html = math(tex, DisplayMode::Inline, &mut out.problems);
                done.push(Event::InlineHtml(html.into()));
            }
            Event::DisplayMath(tex) => {
                let html = math(tex, DisplayMode::Block, &mut out.problems);
                done.push(Event::InlineHtml(
                    format!("<span class=\"equation\" tabindex=\"0\">{html}</span>").into(),
                ));
            }
            other => done.push(other.clone()),
        }
        i += 1;
    }
    html::push_html(&mut out.html, done.into_iter());
    out
}

fn raw(html: String) -> Event<'static> {
    Event::Html(CowStr::from(html))
}

/// If the paragraph starting here holds only images, the number of events inside it.
fn only_media(events: &[Event]) -> Option<usize> {
    let (mut depth, mut images) = (0, 0);
    for (n, event) in events.iter().enumerate() {
        match event {
            Event::End(TagEnd::Paragraph) => return (images > 0).then_some(n),
            Event::Start(Tag::Image { .. }) => {
                depth += 1;
                images += 1;
            }
            Event::End(TagEnd::Image) => depth -= 1,
            Event::SoftBreak | Event::HardBreak => {}
            _ if depth > 0 => {}
            _ => return None,
        }
    }
    None
}

/// The text inside an image tag, and how many events it took up including the end tag.
fn alt_text(events: &[Event]) -> (String, usize) {
    let mut alt = String::new();
    let mut depth = 1;
    for (n, event) in events.iter().enumerate() {
        match event {
            Event::Start(Tag::Image { .. }) => depth += 1,
            Event::End(TagEnd::Image) => {
                depth -= 1;
                if depth == 0 {
                    return (alt, n + 1);
                }
            }
            Event::Text(t) | Event::Code(t) | Event::InlineMath(t) => alt.push_str(t),
            Event::SoftBreak | Event::HardBreak => alt.push(' '),
            _ => {}
        }
    }
    (alt, events.len())
}

fn figure(media: &str, caption: &str) -> String {
    if caption.is_empty() {
        return format!("<figure>{media}</figure>\n");
    }
    format!("<figure>{media}<figcaption>{}</figcaption></figure>\n", escape(caption))
}

/// An `<img>`, or a `<video>` if the file is one. Ending the address with `#loop` makes
/// a video play by itself, silently and over and over, like a GIF.
fn media(url: &str, alt: &str) -> String {
    let (file, fragment) = url.split_once('#').unwrap_or((url, ""));
    let (src, alt) = (escape(file), escape(alt));
    let extension = file.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    if !matches!(extension.as_str(), "mp4" | "webm" | "m4v") {
        return format!("<img src=\"{}\" alt=\"{alt}\" loading=\"lazy\">", escape(url));
    }
    if fragment == "loop" {
        format!("<video src=\"{src}\" aria-label=\"{alt}\" controls autoplay loop muted playsinline></video>")
    } else {
        // #t makes iPhones show the first frame instead of an empty box.
        format!("<video src=\"{src}#t=0.001\" aria-label=\"{alt}\" controls preload=\"metadata\" playsinline></video>")
    }
}

/// LaTeX math to MathML, which browsers draw themselves.
fn math(tex: &str, display_mode: DisplayMode, problems: &mut Vec<String>) -> String {
    let storage = Storage::new();
    let mut events = vec![];
    for event in pulldown_latex::Parser::new(tex, &storage) {
        match event {
            Ok(event) => events.push(Ok::<_, std::fmt::Error>(event)),
            Err(e) => {
                problems.push(format!("LaTeX error in `{}`: {e}", tex.trim()));
                return format!("<code class=\"error\">{}</code>", escape(tex));
            }
        }
    }
    let mut html = String::new();
    let config = RenderConfig { display_mode, ..Default::default() };
    if let Err(e) = push_mathml(&mut html, events.into_iter(), config) {
        problems.push(format!("LaTeX error in `{}`: {e}", tex.trim()));
    }
    // pulldown-latex 0.8.0 escapes the `&` of the space that `\ ` makes.
    html.replace("&amp;nbsp;", "\u{a0}")
}
