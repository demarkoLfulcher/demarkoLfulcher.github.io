use site::{hash, long_date, markdown::render, Config, Page, Site};

fn html(markdown: &str) -> String {
    let out = render(markdown);
    assert!(out.problems.is_empty(), "{:?}", out.problems);
    out.html
}

fn page(url: &str, settings: &str, body: &str) -> Page {
    Page::parse(url, &format!("---\n{settings}\n---\n\n{body}\n")).unwrap()
}

fn site(pages: Vec<Page>) -> Site {
    let config: Config = serde_json::from_str(
        r#"{"title": "Me", "url": "https://example.org", "footer": [], "redirects": {},
            "nav": [{"title": "Home", "url": "/"}, {"title": "Blog", "url": "/posts/"}]}"#,
    )
    .unwrap();
    Site { config, facts: vec![("A".into(), "1 < 2".into()), ("B".into(), "2".into())], pages }
}

#[test]
fn math_becomes_mathml() {
    let inline = html(r"Let $x^2 \ge 0$.");
    assert!(inline.contains("<msup>") && inline.contains("≥"), "{inline}");
    assert!(html("$$\n\\sum_{i=1}^n i\n$$").contains("display=\"block\""));
    assert!(!html(r"$a,\ b$").contains("nbsp"));
    // Prices are not math.
    assert_eq!(html("From $5 to $10."), "<p>From $5 to $10.</p>\n");
}

#[test]
fn broken_math_is_reported() {
    let out = render(r"$\frac{1}{$ and $\nosuchcommand$");
    assert!(!out.problems.is_empty());
    assert!(out.html.contains("class=\"error\""));
}

#[test]
fn videos_gifs_and_pictures() {
    let video = html("![A \"run\"](/media/run.mp4 \"My caption\")");
    assert!(video.starts_with("<figure><video src=\"/media/run.mp4#t=0.001\" aria-label=\"A &quot;run&quot;\" controls"));
    assert!(video.contains("<figcaption>My caption</figcaption>") && !video.contains("autoplay"));
    let looping = html("![Run](/media/run.mp4#loop)");
    assert!(looping.contains("src=\"/media/run.mp4\"") && looping.contains("autoplay loop muted"));
    assert!(html("![Run](/media/run.gif)").contains("<img src=\"/media/run.gif\" alt=\"Run\""));
}

#[test]
fn figures_are_never_inside_a_paragraph() {
    assert!(!html("![a](/a.png)\n![b](/b.mp4)").contains("<p>"));
    // In the middle of a sentence it stays a plain picture.
    assert_eq!(html("x ![a](/a.png) y"), "<p>x <img src=\"/a.png\" alt=\"a\" loading=\"lazy\"> y</p>\n");
}

#[test]
fn latex_figures() {
    let out = render("```tikz A caption\n\\usetikzlibrary{fit}\n\\tikz\\draw (0,0);\n```");
    let (figure, document) = (&out.figures[0], &out.figures[0].document);
    assert!(out.html.contains(&format!("<img src=\"{}\" alt=\"A caption\"", figure.url)));
    assert_eq!(figure.url, format!("/media/figures/{}.svg", hash(document.as_bytes())));
    let at = |s: &str| document.find(s).unwrap();
    assert!(at("\\usetikzlibrary{fit}") < at("\\begin{document}"));
    assert!(at("\\begin{document}") < at("\\tikz\\draw"));
    assert!(!render("```tikz\nx\n```").problems.is_empty(), "a caption is required");
    assert!(html("```rust\nfn main() {}\n```").contains("<pre>"));
}

#[test]
fn page_settings() {
    let p = page("/a/", "title: One: two\ndraft: true", "Body");
    assert_eq!((p.title.as_str(), p.draft, p.body.as_str()), ("One: two", true, "Body"));
    assert!(Page::parse("/a/", "no settings").is_err());
    assert!(Page::parse("/a/", "---\ntitle: A\ndate: 1/2/2027\n---\n").is_err());
    assert!(Page::parse("/a/", "---\ntitle: A\ncolour: red\n---\n").is_err());
    assert_eq!(long_date("2027-01-02").as_deref(), Some("January 2, 2027"));
}

#[test]
fn posts_are_listed_newest_first() {
    let site = site(vec![
        page("/", "title: Me", "{{fact}}\n\n{{recent-posts}}"),
        page("/posts/old/", "title: Old\ndate: 2026-01-01", "x"),
        page("/posts/new/", "title: New & shiny\ndate: 2027-01-01", "x"),
    ]);
    let home = site.render_body(&site.pages[0], 2).html;
    assert!(home.find("New &amp; shiny").unwrap() < home.find("Old").unwrap(), "{home}");
    assert!(home.contains("<strong>A</strong>: 1 &lt; 2</span>"));
    assert!(home.contains("<h2>Recent posts</h2>"));
    let post = site.render_body(&site.pages[1], 0).html;
    assert!(post.contains("<h1>Old</h1>") && post.contains("January 1, 2026"));
    assert!(post.contains("<a href=\"/posts/\" aria-current=\"page\">"));
}
