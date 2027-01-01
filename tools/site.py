#!/usr/bin/env python3
"""Helper for this plain-HTML site. Python 3 standard library only; nothing to install.

The site is ordinary HTML that GitHub Pages serves as-is. This script just keeps
the repetitive parts in sync, so you never have to edit the nav in ten files.

  python3 tools/site.py new-post "Post title"         create posts/<slug>/index.html, then build
  python3 tools/site.py new-page "Page title" [path]  create <path>/index.html, then build
  python3 tools/site.py build                         refresh shared parts, blog lists, feed, sitemap; then check
  python3 tools/site.py check                         report broken internal links and #anchors
  python3 tools/site.py serve [port]                  preview at http://localhost:8000

How `build` works: inside any page, a region like

    <!-- site:header -->
    ...anything...
    <!-- /site:header -->

is replaced with freshly generated HTML. Regions: head, header, footer,
posts (full blog list) and recent-posts (latest few, for the home page).
Everything outside those regions is yours and is never touched. Pages without
markers are left alone entirely.

Site-wide settings (nav links, footer links, redirects) live in tools/site.json.
"""

import argparse
import datetime as dt
import functools
import html
import http.server
import json
import re
import sys
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOOLS = ROOT / "tools"
SKIP_DIRS = {".git", "tools"}
REDIRECT_MARK = "<!-- site:redirect -->"
REGION_RE = re.compile(r"<!-- site:([a-z-]+) -->.*?<!-- /site:\1 -->", re.S)


def load_config():
    return json.loads((TOOLS / "site.json").read_text(encoding="utf-8"))


# ---------------------------------------------------------------- helpers

def html_files():
    for path in sorted(ROOT.rglob("*.html")):
        if not SKIP_DIRS.intersection(path.relative_to(ROOT).parts):
            yield path


def url_for(path):
    """File path -> site URL. posts/x/index.html -> /posts/x/ ; 404.html -> /404.html"""
    rel = path.relative_to(ROOT).as_posix()
    if rel == "index.html":
        return "/"
    if rel.endswith("/index.html"):
        return "/" + rel[: -len("index.html")]
    return "/" + rel


def text_of(fragment):
    """Strip tags and decode entities: '<em>A</em> &amp; B' -> 'A & B'."""
    return html.unescape(re.sub(r"<[^>]+>", "", fragment)).strip()


def attr(value):
    return html.escape(value, quote=True)


def find(pattern, text):
    m = re.search(pattern, text, re.S | re.I)
    return m.group(1) if m else None


def nice_date(iso):
    d = dt.date.fromisoformat(iso)
    return f"{d:%b} {d.day}, {d.year}"


def slugify(title):
    slug = re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")
    if not slug:
        sys.exit(f"Can't make a URL out of {title!r}; pass an explicit path.")
    return slug


# ---------------------------------------------------------------- generated parts

def render_head(cfg, page_url, src):
    title = text_of(find(r"<title>(.*?)</title>", src) or cfg["title"])
    desc = html.unescape(find(r'<meta name="description" content="(.*?)"', src) or "")
    is_post = page_url.startswith("/posts/") and page_url != "/posts/"
    lines = [
        '<meta charset="utf-8">',
        '<meta name="viewport" content="width=device-width, initial-scale=1">',
        '<link rel="stylesheet" href="/css/style.css">',
        '<link rel="icon" href="/favicon.svg" type="image/svg+xml">',
        f'<link rel="alternate" type="application/atom+xml" title="{attr(cfg["title"])}" href="/feed.xml">',
    ]
    if page_url != "/404.html":
        full = cfg["url"] + page_url
        lines += [
            f'<link rel="canonical" href="{attr(full)}">',
            f'<meta property="og:url" content="{attr(full)}">',
        ]
    lines += [
        f'<meta property="og:type" content="{"article" if is_post else "website"}">',
        f'<meta property="og:title" content="{attr(title)}">',
    ]
    if desc:
        lines.append(f'<meta property="og:description" content="{attr(desc)}">')
    return "\n".join(lines)


def render_header(cfg, page_url):
    links = []
    for item in cfg["nav"]:
        href = item["url"]
        here = page_url == "/" if href == "/" else page_url.startswith(href)
        current = ' aria-current="page"' if here else ""
        title = item["title"]
        links.append(f'    <a href="{attr(href)}" data-label="{attr(title.lower())}"{current}><span>{html.escape(title)}</span></a>')
    # Home shows the email address in big type; every other page shows the name and links home.
    if page_url == "/":
        big = f'<a href="mailto:{attr(cfg["email"])}">{html.escape(cfg["email"])}</a>'
        pic = cfg["portrait"]
        portrait = [f'  <img class="portrait" src="{attr(pic["src"])}" alt="{attr(pic["alt"])}" width="200" height="257">']
    else:
        big = f'<a href="/">{html.escape(cfg["title"])}</a>'
        portrait = []
    return "\n".join([
        '<a class="skip" href="#main">Skip to content</a>',
        '<header class="masthead">',
        f"  {big}",
        '  <img class="logo" src="/images/atoms-lab.png" alt="ATOMS Lab logo" width="600" height="406">',
        "</header>",
        '<div class="side">',
        *portrait,
        '  <nav aria-label="Main">',
        *links,
        "  </nav>",
        "</div>",
    ])


def render_footer(cfg):
    links = [f'    <a href="{attr(i["url"])}">{html.escape(i["title"])}</a>' for i in cfg["footer_links"]]
    return "\n".join([
        '<footer class="site-footer">',
        '  <nav aria-label="Elsewhere">',
        *links,
        "  </nav>",
        f'  <p>&copy; {html.escape(cfg["author"])}</p>',
        "</footer>",
    ])


def collect_posts():
    posts = []
    for path in sorted((ROOT / "posts").glob("*/index.html")):
        src = path.read_text(encoding="utf-8")
        title = find(r"<h1[^>]*>(.*?)</h1>", src)
        date = find(r'<time[^>]*datetime="(\d{4}-\d{2}-\d{2})"', src)
        if not title or not date:
            sys.exit(f"{path.relative_to(ROOT)}: a post needs an <h1> title and a <time datetime=\"YYYY-MM-DD\">.")
        desc = html.unescape(find(r'<meta name="description" content="(.*?)"', src) or "")
        posts.append({"url": url_for(path), "title": text_of(title), "date": date, "summary": desc})
    posts.sort(key=lambda p: (p["date"], p["title"]), reverse=True)
    return posts


def render_post_list(posts):
    if not posts:
        return '<p class="muted">No posts yet. Check back soon.</p>'
    items = []
    for p in posts:
        summary = f"\n      <p>{html.escape(p['summary'])}</p>" if p["summary"] else ""
        items.append(
            f'  <li>\n    <time datetime="{p["date"]}">{nice_date(p["date"])}</time>\n'
            f'    <div>\n      <a href="{attr(p["url"])}">{html.escape(p["title"])}</a>{summary}\n    </div>\n  </li>'
        )
    return '<ul class="post-list">\n' + "\n".join(items) + "\n</ul>"


def render_recent_posts(cfg, posts):
    if not posts:
        return ""  # the whole section stays hidden until the first post exists
    recent = posts[: cfg.get("recent_posts_on_home", 3)]
    return (
        '<h2 id="recent-posts">Recent posts</h2>\n'
        + render_post_list(recent)
        + '\n<p><a href="/posts/">All posts &rarr;</a></p>'
    )


def render_feed(cfg, posts):
    base = cfg["url"]
    updated = (posts[0]["date"] if posts else "2026-01-01") + "T00:00:00Z"
    entries = []
    for p in posts:
        entries.append(
            "  <entry>\n"
            f"    <title>{html.escape(p['title'])}</title>\n"
            f'    <link href="{attr(base + p["url"])}"/>\n'
            f"    <id>{html.escape(base + p['url'])}</id>\n"
            f"    <updated>{p['date']}T00:00:00Z</updated>\n"
            f"    <summary>{html.escape(p['summary'])}</summary>\n"
            "  </entry>"
        )
    return "\n".join([
        '<?xml version="1.0" encoding="utf-8"?>',
        '<feed xmlns="http://www.w3.org/2005/Atom">',
        f"  <title>{html.escape(cfg['title'])}</title>",
        f'  <link href="{attr(base)}/"/>',
        f'  <link rel="self" href="{attr(base)}/feed.xml"/>',
        f"  <id>{html.escape(base)}/</id>",
        f"  <updated>{updated}</updated>",
        f"  <author><name>{html.escape(cfg['author'])}</name></author>",
        *entries,
        "</feed>",
        "",
    ])


def render_redirect(cfg, target):
    t = attr(target)
    return "\n".join([
        "<!doctype html>",
        '<html lang="en">',
        REDIRECT_MARK,
        '<meta charset="utf-8">',
        "<title>Redirecting&hellip;</title>",
        f'<link rel="canonical" href="{attr(cfg["url"])}{t}">',
        '<meta name="robots" content="noindex">',
        f'<meta http-equiv="refresh" content="0; url={t}">',
        f'<p>This page has moved to <a href="{t}">{t}</a>.</p>',
        "</html>",
        "",
    ])


def redirect_path(url):
    rel = url.lstrip("/")
    return ROOT / (rel + "index.html" if url.endswith("/") else rel)


# ---------------------------------------------------------------- commands

def write_if_changed(path, text):
    if path.exists() and path.read_text(encoding="utf-8") == text:
        return False
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    print(f"  updated {path.relative_to(ROOT)}")
    return True


def build(_args=None):
    cfg = load_config()

    # Redirect stubs: write the configured ones, delete any we generated earlier that were removed.
    wanted = {redirect_path(src): dst for src, dst in cfg.get("redirects", {}).items()}
    for path in html_files():
        if path not in wanted and REDIRECT_MARK in path.read_text(encoding="utf-8"):
            path.unlink()
            if path.parent != ROOT and not any(path.parent.iterdir()):
                path.parent.rmdir()
            print(f"  removed old redirect {path.relative_to(ROOT)}")
    for path, target in wanted.items():
        write_if_changed(path, render_redirect(cfg, target))

    posts = collect_posts()
    post_list = render_post_list(posts)
    recent = render_recent_posts(cfg, posts)
    footer = render_footer(cfg)

    sitemap_urls = []
    for path in html_files():
        src = path.read_text(encoding="utf-8")
        if REDIRECT_MARK in src:
            continue
        page_url = url_for(path)
        parts = {
            "head": render_head(cfg, page_url, src),
            "header": render_header(cfg, page_url),
            "footer": footer,
            "posts": post_list,
            "recent-posts": recent,
        }

        def fill(m):
            name = m.group(1)
            if name not in parts:
                sys.exit(f"{path.relative_to(ROOT)}: unknown region <!-- site:{name} -->")
            body = parts[name]
            return f"<!-- site:{name} -->\n{body}\n<!-- /site:{name} -->" if body else f"<!-- site:{name} -->\n<!-- /site:{name} -->"

        out = REGION_RE.sub(fill, src)
        write_if_changed(path, out)
        if "<!-- site:head -->" in src and page_url != "/404.html" and 'content="noindex"' not in src:
            sitemap_urls.append(cfg["url"] + page_url)

    write_if_changed(ROOT / "feed.xml", render_feed(cfg, posts))
    sitemap = "\n".join(
        ['<?xml version="1.0" encoding="UTF-8"?>',
         '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">',
         *[f"  <url><loc>{html.escape(u)}</loc></url>" for u in sitemap_urls],
         "</urlset>", ""])
    write_if_changed(ROOT / "sitemap.xml", sitemap)
    write_if_changed(ROOT / "robots.txt", f"User-agent: *\nAllow: /\nSitemap: {cfg['url']}/sitemap.xml\n")
    write_if_changed(ROOT / ".nojekyll", "")
    print(f"Built: {len(sitemap_urls)} pages, {len(posts)} posts.")
    return check()


class _Scan(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids, self.links = set(), []

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if a.get("id"):
            self.ids.add(a["id"])
        if tag == "a" and a.get("name"):
            self.ids.add(a["name"])
        for key in ("href", "src"):
            if a.get(key) and tag in ("a", "link", "img", "script", "source", "iframe"):
                self.links.append(a[key])
        if tag == "meta" and a.get("http-equiv", "").lower() == "refresh":
            m = re.search(r"url=(\S+)", a.get("content", ""))
            if m:
                self.links.append(m.group(1))


@functools.lru_cache(maxsize=None)
def _scan(path):
    s = _Scan()
    s.feed(path.read_text(encoding="utf-8"))
    return s


def _resolve(url_path):
    """Site URL path -> file on disk the way GitHub Pages resolves it, or None."""
    rel = url_path.lstrip("/")
    candidates = [rel + "index.html"] if url_path.endswith("/") else [rel, rel + ".html", rel + "/index.html"]
    for c in candidates:
        p = ROOT / c
        if p.is_file():
            return p
    return None


def check(_args=None):
    _scan.cache_clear()
    problems = []
    for path in html_files():
        page_url = url_for(path)
        for link in _scan(path).links:
            if re.match(r"^[a-z][a-z0-9+.-]*:|^//", link, re.I):
                continue  # external (https:, mailto:, ...) — not checked
            target, _, anchor = link.partition("#")
            target = target.split("?")[0]
            if not target:
                dest = path
            else:
                if not target.startswith("/"):
                    base = page_url if page_url.endswith("/") else page_url.rsplit("/", 1)[0] + "/"
                    target = base + target
                dest = _resolve(target)
            where = path.relative_to(ROOT)
            if dest is None:
                problems.append(f"{where}: broken link {link}")
            elif anchor and dest.suffix == ".html" and anchor not in _scan(dest).ids:
                problems.append(f"{where}: {link} points to a missing #{anchor}")
    if problems:
        print("Problems found:")
        for p in problems:
            print("  " + p)
        return 1
    print("Links OK.")
    return 0


def _from_template(name, dest, **values):
    if dest.exists():
        sys.exit(f"{dest.relative_to(ROOT)} already exists.")
    text = (TOOLS / "templates" / name).read_text(encoding="utf-8")
    for key, value in values.items():
        text = text.replace("{{" + key + "}}", value)
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(text, encoding="utf-8")
    print(f"Created {dest.relative_to(ROOT)}")


def new_post(args):
    date = args.date or dt.date.today().isoformat()
    dt.date.fromisoformat(date)  # validate
    slug = args.slug or slugify(args.title)
    dest = ROOT / "posts" / slug / "index.html"
    _from_template("post.html", dest, title=html.escape(args.title), date=date, date_long=nice_date(date))
    status = build()
    print(f"\nNow write your post in {dest.relative_to(ROOT)}  (URL: /posts/{slug}/)")
    return status


def new_page(args):
    path = (args.path or slugify(args.title)).strip("/")
    dest = ROOT / path / "index.html"
    _from_template("page.html", dest, title=html.escape(args.title))
    status = build()
    print(f"\nNow write your page in {dest.relative_to(ROOT)}  (URL: /{path}/)")
    print('To show it in the top menu, add {"title": ..., "url": "/' + path + '/"} to "nav" in tools/site.json and run build.')
    return status


def serve(args):
    handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(ROOT))
    with http.server.ThreadingHTTPServer(("127.0.0.1", args.port), handler) as httpd:
        print(f"Previewing at http://localhost:{args.port}/  (Ctrl+C to stop)")
        try:
            httpd.serve_forever()
        except KeyboardInterrupt:
            pass
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("build", help="refresh shared parts, blog lists, feed and sitemap").set_defaults(func=build)
    sub.add_parser("check", help="check internal links").set_defaults(func=check)
    p = sub.add_parser("new-post", help="start a blog post")
    p.add_argument("title")
    p.add_argument("--date", help="YYYY-MM-DD (default: today)")
    p.add_argument("--slug", help="URL name (default: from the title)")
    p.set_defaults(func=new_post)
    p = sub.add_parser("new-page", help="start a page")
    p.add_argument("title")
    p.add_argument("path", nargs="?", help="URL path, e.g. talks or research/lean (default: from the title)")
    p.set_defaults(func=new_page)
    p = sub.add_parser("serve", help="preview locally")
    p.add_argument("port", nargs="?", type=int, default=8000)
    p.set_defaults(func=serve)
    args = parser.parse_args()
    sys.exit(args.func(args))


if __name__ == "__main__":
    main()
