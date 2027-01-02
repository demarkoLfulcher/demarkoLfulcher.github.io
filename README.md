# demarkolfulcher.github.io

Personal site of DeMarko Fulcher, written in Rust and WebAssembly. Pages are Markdown files with
LaTeX math, LaTeX figures, videos and GIFs. GitHub Pages serves the finished files from this repository.

## Everyday tasks

Run these from anywhere in the repository. They need Rust (`cargo`); see [Tools](#tools) for the rest.

| Task | Command |
|---|---|
| Preview, drafts included | `cargo site serve`, then open http://localhost:8000 and refresh after each change |
| Start a blog post | `cargo site new-post "My post title"` |
| Start a page | `cargo site new-page "Talks"` |
| Add a video, GIF or picture | `cargo site add-media ~/Videos/run.avi` |
| Write the finished files | `cargo site build` |
| Only check links and media | `cargo site check` |

To publish: run `cargo site build`, commit everything and push. New posts and pages start with
`draft: true`; delete that line when they're ready.

## Writing

`content/examples.md` shows everything below in use. Open http://localhost:8000/examples/ while
`cargo site serve` is running; it's a draft, so it isn't a page on the public site.

| What | How |
|---|---|
| Symbols in a sentence | `$\beta = 1 / k_B T$` |
| Equation on its own line | `$$ ... $$`, including `align`, `cases` and matrices |
| Graph or diagram | a code block starting with ```` ```tikz The caption ```` (TikZ, pgfplots, tikz-cd or any other LaTeX) |
| Picture or GIF | `![Description](/media/name.gif "Caption")` |
| Video | `![Description](/media/name.mp4 "Caption")` |
| Video that plays by itself and repeats | `![Description](/media/name.mp4#loop "Caption")` |

The description is for people who can't see the picture or video.

`add-media` converts videos to H.264 MP4, at most 1280 pixels wide, because files written by simulation
tools often don't play in browsers. Pictures and GIFs are copied unchanged, including any location stored
in a photo. GIFs over 10 MB become looping videos.

Size limits: GitHub refuses files over 100 MB, and a GitHub Pages site can be at most 1 GB. `build`
mentions anything over 10 MB, which is slow to load on a phone.

## Layout

```
content/            what the site says; edit this
  index.md          home page
  projects/ posts/  one file per project and blog post
  site.json         menu, footer links, redirects from old addresses
  facts.txt         the home page shows one of these at random
media/              videos, GIFs and pictures (media/figures/ is written by build)
images/ css/ fonts/ home page photo, styling, math font
src/lib.rs          what a page is and how it becomes HTML
src/markdown.rs     Markdown, LaTeX math, figures, video
src/web.rs          browser-only code
src/main.rs, cli/   the `cargo site` command
pkg/                the compiled WebAssembly, and the content it draws from
```

The `index.html` files, `404.html`, `feed.xml`, `sitemap.xml` and `robots.txt` are written by `build`.
Don't edit them.

## How it works

The code in `src/` is compiled twice. The `cargo site` command uses it to write every page as a complete
HTML file. The browser uses the same code, as WebAssembly, to draw the next page when you click a link,
without loading a new one. Because the HTML files are complete, search engines can read the site and it
works in browsers that don't run WebAssembly.

Math becomes MathML, which browsers draw themselves. Figures are drawn by LaTeX once, saved as SVG in
`media/figures/`, and only drawn again when their code changes.

After changing the code in `src/`, run `cargo test`, `cargo site wasm` and `cargo site build`. Changes to
`content/`, `css/` or `media/` only need `build`.

## Tools

`nix develop` starts a shell with everything. Without Nix, install what you need:

| For | Tools |
|---|---|
| Writing, previewing and building | Rust |
| New or changed figures | LaTeX with `standalone`, `pgfplots`, `tikz-cd`; `dvisvgm` |
| Adding videos | `ffmpeg` |
| `cargo site wasm` | the `wasm32-unknown-unknown` target, `lld`, `wasm-opt`, and the `wasm-bindgen` command in the version that `Cargo.toml` names |

The math font is Latin Modern Math, under the GUST Font License.
