//! The website as a library: what a page is, and how to turn it into HTML.
//!
//! The `site` command uses this to write the HTML files. The browser uses the same
//! code, compiled to WebAssembly (see `web.rs`), to draw a page when you click a link.

pub mod markdown;
#[cfg(target_arch = "wasm32")]
mod web;

use markdown::{escape, Rendered};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Everything in `content/`, parsed.
#[derive(Serialize, Deserialize)]
pub struct Site {
    pub config: Config,
    /// Lines of `content/facts.txt`; the home page shows one at random.
    pub facts: Vec<(String, String)>,
    pub pages: Vec<Page>,
}

/// `content/site.json`.
#[derive(Serialize, Deserialize)]
pub struct Config {
    pub title: String,
    /// Address of the site, without a trailing slash.
    pub url: String,
    pub nav: Vec<Link>,
    pub footer: Vec<Link>,
    /// Old address to new address.
    pub redirects: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
pub struct Link {
    pub title: String,
    pub url: String,
}

/// One Markdown file.
#[derive(Serialize, Deserialize)]
pub struct Page {
    pub url: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// `YYYY-MM-DD`. A page with a date is a blog post.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Drafts show up in `cargo site serve` but are never published.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub draft: bool,
    /// Markdown, without the settings block.
    pub body: String,
}

impl Page {
    /// Parses a Markdown file that starts with a `---` block of `name: value` settings.
    pub fn parse(url: &str, text: &str) -> Result<Page, String> {
        let text = text.replace("\r\n", "\n");
        let (settings, body) = text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .ok_or("must start with a settings block between two --- lines")?;
        let mut page = Page {
            url: url.into(),
            title: String::new(),
            description: String::new(),
            date: None,
            draft: false,
            body: body.trim().into(),
        };
        for line in settings.lines().filter(|l| !l.trim().is_empty()) {
            let (name, value) = line
                .split_once(':')
                .ok_or_else(|| format!("expected `name: value`, found `{line}`"))?;
            let value = value.trim();
            match name.trim() {
                "title" => page.title = value.into(),
                "description" => page.description = value.into(),
                "date" => {
                    long_date(value).ok_or_else(|| format!("date `{value}` is not YYYY-MM-DD"))?;
                    page.date = Some(value.into());
                }
                "draft" => page.draft = value == "true",
                other => return Err(format!("unknown setting `{other}`")),
            }
        }
        if page.title.is_empty() {
            return Err("has no title".into());
        }
        Ok(page)
    }
}

impl Site {
    pub fn page(&self, url: &str) -> Option<&Page> {
        self.pages.iter().find(|p| p.url == url)
    }

    /// Blog posts, newest first.
    pub fn posts(&self) -> Vec<&Page> {
        let mut posts: Vec<_> = self.pages.iter().filter(|p| p.date.is_some()).collect();
        posts.sort_by(|a, b| b.date.cmp(&a.date).then(a.url.cmp(&b.url)));
        posts
    }

    /// What the browser tab says.
    pub fn tab_title(&self, page: &Page) -> String {
        if page.title == self.config.title {
            page.title.clone()
        } else {
            format!("{} · {}", page.title, self.config.title)
        }
    }

    /// Everything inside `<body>`. `fact` picks which of the facts to show.
    pub fn render_body(&self, page: &Page, fact: usize) -> Rendered {
        let mut text = page
            .body
            .replace("{{fact}}", &self.fact(fact))
            .replace("{{posts}}", &self.post_list(usize::MAX))
            .replace("{{recent-posts}}", &self.recent_posts());
        if let Some(date) = &page.date {
            // Blank lines around the HTML let Markdown continue after it.
            text = format!(
                "<h1>{}</h1>\n<p><em><time datetime=\"{date}\">{}</time></em></p>\n\n{text}\n\n[← All posts](/posts/)",
                escape(&page.title),
                long_date(date).unwrap_or_default(),
            );
        }
        let mut out = markdown::render(&text);
        out.html = format!(
            "<a class=\"skip\" href=\"#main\">Skip to content</a>\n\
             <header>\n<nav aria-label=\"Main\">\n{}</nav>\n</header>\n\
             <main id=\"main\" tabindex=\"-1\">\n{}</main>\n\
             <footer>\n<nav aria-label=\"Elsewhere\">\n{}</nav>\n</footer>\n",
            links(&self.config.nav, &page.url),
            out.html,
            links(&self.config.footer, &page.url),
        );
        out
    }

    fn fact(&self, n: usize) -> String {
        match self.facts.get(n % self.facts.len().max(1)) {
            Some((label, value)) => format!(
                "<span id=\"fact\"><strong>{}</strong>: {}</span>",
                escape(label),
                escape(value)
            ),
            None => String::new(),
        }
    }

    fn post_list(&self, limit: usize) -> String {
        let posts = self.posts();
        if posts.is_empty() {
            return "No posts yet. Check back soon.".into();
        }
        let items: String = posts
            .iter()
            .take(limit)
            .map(|p| {
                format!(
                    "<li><a href=\"{}\">{}</a> <em>{}</em><br>{}</li>\n",
                    escape(&p.url),
                    escape(&p.title),
                    p.date.as_deref().and_then(long_date).unwrap_or_default(),
                    escape(&p.description)
                )
            })
            .collect();
        format!("<ul>\n{items}</ul>\n")
    }

    fn recent_posts(&self) -> String {
        if self.posts().is_empty() {
            return String::new();
        }
        format!("## Recent posts\n\n{}", self.post_list(3))
    }
}

fn links(links: &[Link], current: &str) -> String {
    links
        .iter()
        .map(|l| {
            // A section stays marked on the pages below it; "/" only matches itself.
            let here = l.url == current || (l.url.len() > 1 && current.starts_with(&l.url));
            format!(
                "<a href=\"{}\"{}>{}</a>\n",
                escape(&l.url),
                if here { " aria-current=\"page\"" } else { "" },
                escape(&l.title)
            )
        })
        .collect()
}

/// `2026-10-01` to `October 1, 2026`.
pub fn long_date(iso: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "January", "February", "March", "April", "May", "June", "July", "August", "September",
        "October", "November", "December",
    ];
    let parts: Vec<&str> = iso.split('-').collect();
    let [y, m, d] = parts[..] else { return None };
    if (y.len(), m.len(), d.len()) != (4, 2, 2) {
        return None;
    }
    let month = MONTHS.get(m.parse::<usize>().ok()?.checked_sub(1)?)?;
    let day = d.parse::<u32>().ok().filter(|d| (1..=31).contains(d))?;
    Some(format!("{month} {day}, {}", y.parse::<u32>().ok()?))
}

/// FNV-1a. Names figure files and versions URLs; it is not for security.
pub fn hash(bytes: &[u8]) -> String {
    let h = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    });
    format!("{h:016x}")
}
