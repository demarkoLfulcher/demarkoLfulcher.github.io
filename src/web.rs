//! The part that only runs in the browser.
//!
//! Every page is also a complete HTML file, so the site works before this loads, and if it
//! never does. Once it has loaded, links between pages are drawn here, with no page load.

use crate::Site;
use std::cell::RefCell;
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Document, Element, HtmlAnchorElement, HtmlElement, HtmlVideoElement, MouseEvent, RequestCache,
    RequestInit, Response, Window,
};

type Result<T = ()> = std::result::Result<T, JsValue>;

thread_local! {
    /// Path of the page on screen.
    static SHOWN: RefCell<String> = const { RefCell::new(String::new()) };
}

fn window() -> Window {
    web_sys::window().expect("runs in a browser")
}

fn document() -> Document {
    window().document().expect("has a document")
}

#[wasm_bindgen(start)]
async fn start() -> Result {
    // "No cache" still uses the saved copy, after asking the server whether it is current.
    let options = RequestInit::new();
    options.set_cache(RequestCache::NoCache);
    let request = window().fetch_with_str_and_init("/pkg/content.json", &options);
    let response: Response = JsFuture::from(request).await?.dyn_into()?;
    let text = JsFuture::from(response.text()?).await?.as_string().ok_or("not text")?;
    let site: Site = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let site: &'static Site = Box::leak(Box::new(site)); // lives as long as the tab

    SHOWN.set(window().location().pathname()?);
    if let Some(span) = document().get_element_by_id("fact") {
        span.set_outer_html(&site.fact(random()));
    }
    calm_videos()?;

    let click = Closure::<dyn Fn(MouseEvent)>::new(move |event| {
        if let Some(link) = internal_link(site, &event) {
            event.prevent_default();
            let _ = go_to(site, &link);
        }
    });
    document().add_event_listener_with_callback("click", click.as_ref().unchecked_ref())?;
    click.forget();

    let back = Closure::<dyn Fn()>::new(move || {
        let _ = went_back(site);
    });
    window().add_event_listener_with_callback("popstate", back.as_ref().unchecked_ref())?;
    back.forget();
    Ok(())
}

fn random() -> usize {
    (js_sys::Math::random() * 1e6) as usize
}

/// The link that was clicked, if it is a plain click on a link to another page of this site.
fn internal_link(site: &Site, event: &MouseEvent) -> Option<HtmlAnchorElement> {
    let modified = event.ctrl_key() || event.meta_key() || event.shift_key() || event.alt_key();
    if event.default_prevented() || event.button() != 0 || modified {
        return None;
    }
    let target: Element = event.target()?.dyn_into().ok()?;
    let link: HtmlAnchorElement = target.closest("a[href]").ok()??.dyn_into().ok()?;
    let here = window().location();
    let ours = link.origin() == here.origin().ok()?
        && link.pathname() != here.pathname().ok()?
        && !link.has_attribute("target")
        && !link.has_attribute("download")
        && site.page(&link.pathname()).is_some();
    ours.then_some(link)
}

fn go_to(site: &Site, link: &HtmlAnchorElement) -> Result {
    let hash = link.hash();
    window().history()?.push_state_with_url(&JsValue::NULL, "", Some(&link.href()))?;
    show(site, &link.pathname())?;
    match document().get_element_by_id(hash.trim_start_matches('#')) {
        Some(section) => section.scroll_into_view(),
        None => window().scroll_to_with_x_and_y(0.0, 0.0),
    }
    Ok(())
}

/// Back and forward buttons. Also runs for #links within a page, which need no drawing.
fn went_back(site: &Site) -> Result {
    let path = window().location().pathname()?;
    if SHOWN.with_borrow(|shown| *shown == path) {
        return Ok(());
    }
    if site.page(&path).is_none() {
        return window().location().reload();
    }
    show(site, &path)
}

fn show(site: &Site, path: &str) -> Result {
    let page = site.page(path).ok_or("no such page")?;
    let document = document();
    document.set_title(&site.tab_title(page));
    if let Some(link) = document.query_selector("link[rel=canonical]")? {
        link.set_attribute("href", &format!("{}{path}", site.config.url))?;
    }
    document.body().ok_or("no <body>")?.set_inner_html(&site.render_body(page, random()).html);
    SHOWN.set(path.into());
    calm_videos()?;
    // Keyboard and screen reader users start at the new page's content.
    if let Some(main) = document.get_element_by_id("main") {
        main.unchecked_into::<HtmlElement>().focus()?;
    }
    Ok(())
}

/// Stops looping videos for people who ask their device for less motion.
fn calm_videos() -> Result {
    let calm = window()
        .match_media("(prefers-reduced-motion: reduce)")?
        .is_some_and(|query| query.matches());
    if calm {
        let videos = document().query_selector_all("video[autoplay]")?;
        for i in 0..videos.length() {
            let video: HtmlVideoElement = videos.get(i).ok_or("gone")?.unchecked_into();
            video.set_autoplay(false);
            video.pause()?;
        }
    }
    Ok(())
}
