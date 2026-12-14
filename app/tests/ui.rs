//! The interface, driven the way a reader drives it, in a real browser.
//!
//! Each test mounts the whole app, opens a document through its file input,
//! selects text in the frame, presses the app's own buttons and reads the
//! result off the page. Only what a reader cannot do by hand is done by
//! script: the selection is set rather than dragged, and the pointer events
//! are dispatched rather than clicked. Real input was checked in phase 0.

use std::time::Duration;

use html_annotator::Span;
use html_annotator_app::dom::Page;
use html_annotator_app::ui::App;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Document, Element, HtmlElement, HtmlIFrameElement, Window};

wasm_bindgen_test_configure!(run_in_browser);

const STYLE: &str = include_str!("../assets/style.css");

const DOCUMENT: &str = "<!doctype html><html><head><meta charset=utf-8><title>Toy report</title></head>\
<body><h2>Setup</h2><p>Let the alphabet be finite.</p>\
<h2>Convergence</h2><p>Under assumption A2, the value converges at rate \
<math><mi>O</mi><mo>(</mo><mn>1</mn><mo>/</mo><mi>n</mi><mo>)</mo></math>. This follows.</p></body></html>";

// ------------------------------------------------------------------ harness

/// The app, mounted on a fresh element of the test page.
struct Mounted<H> {
    root: HtmlElement,
    _handle: H,
}

fn mount() -> Mounted<impl Sized> {
    let document = host();
    if document.get_element_by_id("app-style").is_none() {
        let style = document.create_element("style").unwrap();
        style.set_id("app-style");
        style.set_text_content(Some(STYLE));
        document.head().unwrap().append_child(&style).unwrap();
    }
    let root: HtmlElement = document.create_element("div").unwrap().unchecked_into();
    root.set_attribute(
        "style",
        "position: fixed; inset: 0; display: flex; flex-direction: column; \
         background: white; z-index: 1",
    )
    .unwrap();
    document.body().unwrap().append_child(&root).unwrap();
    let handle = leptos::mount::mount_to(root.clone(), || view! { <App /> });
    Mounted {
        root,
        _handle: handle,
    }
}

impl<H> Drop for Mounted<H> {
    fn drop(&mut self) {
        self.root.remove();
    }
}

impl<H> Mounted<H> {
    /// Open `html` through the app's file input, as if picked from disk,
    /// and wait for the frame to be read.
    async fn open(&self, name: &str, html: &str) -> (Window, Document) {
        let bytes = js_sys::Uint8Array::from(html.as_bytes());
        let parts = js_sys::Array::of1(&bytes);
        let file = web_sys::File::new_with_u8_array_sequence(&parts, name).unwrap();
        let transfer = web_sys::DataTransfer::new().unwrap();
        transfer.items().add_with_file(&file).unwrap();
        let input: web_sys::HtmlInputElement = self.find("input[type=file]").unchecked_into();
        input.set_files(transfer.files().as_ref());
        input.dispatch_event(&event("change")).unwrap();
        until("the frame to be read", || self.frame().is_some()).await;
        self.frame().unwrap()
    }

    /// The frame's window and document, once the app has painted into it.
    fn frame(&self) -> Option<(Window, Document)> {
        let iframe: HtmlIFrameElement = self.root.query_selector("iframe").ok()??.unchecked_into();
        let document = iframe.content_document()?;
        // The painter's stylesheet is the last thing installed on load.
        let ready = document
            .query_selector("head > style")
            .ok()
            .flatten()
            .and_then(|style| style.text_content())
            .is_some_and(|css| css.contains("::highlight(html-annotator)"));
        ready.then(|| (iframe.content_window().unwrap(), document))
    }

    fn find(&self, selector: &str) -> Element {
        self.root
            .query_selector(selector)
            .unwrap()
            .unwrap_or_else(|| panic!("nothing matches {selector}"))
    }

    fn has(&self, selector: &str) -> bool {
        self.root.query_selector(selector).unwrap().is_some()
    }

    fn count(&self, selector: &str) -> u32 {
        self.root.query_selector_all(selector).unwrap().length()
    }

    fn text(&self, selector: &str) -> String {
        self.find(selector).text_content().unwrap_or_default()
    }

    /// Click the button labelled `label` inside `within`.
    fn press(&self, within: &str, label: &str) {
        let buttons = self
            .root
            .query_selector_all(&format!("{within} button"))
            .unwrap();
        let button = (0..buttons.length())
            .filter_map(|i| buttons.get(i))
            .find(|b| b.text_content().unwrap_or_default().trim() == label)
            .unwrap_or_else(|| panic!("no button {label:?} in {within}"));
        button.unchecked_into::<HtmlElement>().click();
    }

    /// Type `text` into the editor, as the input event delivers it.
    fn type_comment(&self, text: &str) {
        let area: web_sys::HtmlTextAreaElement =
            self.find(".overlay.editor textarea").unchecked_into();
        area.set_value(text);
        area.dispatch_event(&event("input")).unwrap();
    }
}

fn host() -> Document {
    web_sys::window().unwrap().document().unwrap()
}

fn event(name: &str) -> web_sys::Event {
    let init = web_sys::EventInit::new();
    init.set_bubbles(true);
    web_sys::Event::new_with_event_init_dict(name, &init).unwrap()
}

/// Release the pointer at `(x, y)` of the frame's viewport.
fn release(document: &Document, x: f64, y: f64) {
    let init = web_sys::MouseEventInit::new();
    init.set_bubbles(true);
    init.set_client_x(x as i32);
    init.set_client_y(y as i32);
    let event = web_sys::MouseEvent::new_with_mouse_event_init_dict("pointerup", &init).unwrap();
    document.dispatch_event(&event).unwrap();
}

/// Select `from` .. `to` (inclusive of `to`) in the frame and release the
/// pointer, as at the end of a drag.
fn select_text(window: &Window, document: &Document, from: &str, to: &str) {
    let page = Page::read(document).unwrap();
    let text = page.projection.as_str();
    let start = text.find(from).unwrap();
    let end = start + text[start..].find(to).unwrap() + to.len();
    let cp = |byte: usize| text[..byte].chars().count();
    let range = page
        .range_of(document, Span::new(cp(start), cp(end)))
        .unwrap();
    let selection = window.get_selection().unwrap().unwrap();
    selection.remove_all_ranges().unwrap();
    selection.add_range(&range).unwrap();
    release(document, 0.0, 0.0);
}

/// The centre of the first box of `needle` in the frame.
fn centre_of(document: &Document, needle: &str) -> (f64, f64) {
    let page = Page::read(document).unwrap();
    let text = page.projection.as_str();
    let start = text[..text.find(needle).unwrap()].chars().count();
    let rect = page.rects(document, Span::new(start, start + 1))[0];
    (
        (rect.left + rect.right) / 2.0,
        (rect.top + rect.bottom) / 2.0,
    )
}

/// How many ranges the frame paints on highlight `name`.
fn painted(window: &Window, name: &str) -> u32 {
    let css = js_sys::Reflect::get(window, &JsValue::from_str("CSS")).unwrap();
    let registry = js_sys::Reflect::get(&css, &JsValue::from_str("highlights")).unwrap();
    let get: js_sys::Function = js_sys::Reflect::get(&registry, &JsValue::from_str("get"))
        .unwrap()
        .unchecked_into();
    let highlight = get.call1(&registry, &JsValue::from_str(name)).unwrap();
    if highlight.is_undefined() {
        return 0;
    }
    js_sys::Reflect::get(&highlight, &JsValue::from_str("size"))
        .unwrap()
        .as_f64()
        .unwrap() as u32
}

async fn sleep(duration: Duration) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                &resolve,
                duration.as_millis() as i32,
            )
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

/// Wait for `test` to hold: the interface updates after the event that
/// changes it, not during.
async fn until(what: &str, test: impl Fn() -> bool) {
    for _ in 0..250 {
        if test() {
            return;
        }
        sleep(Duration::from_millis(20)).await;
    }
    panic!("timed out waiting for {what}");
}

// -------------------------------------------------------------------- tests

#[wasm_bindgen_test]
async fn a_selection_becomes_a_comment() {
    let app = mount();
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    assert_eq!(app.text(".sidebar h2"), "No annotations yet");

    // Stopping inside the formula takes all of it.
    select_text(&window, &document, "the value converges", "O(1");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Comment");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    assert!(
        app.text(".overlay.editor blockquote")
            .contains("the value converges at rate O(1/n)")
    );
    app.type_comment("Is this bound tight?");
    app.press(".overlay.editor", "Save");

    until("the entry", || app.count(".sidebar .entry") == 1).await;
    assert!(!app.has(".overlay"));
    assert_eq!(app.text(".sidebar h2"), "1 annotation");
    assert_eq!(app.text(".sidebar .group"), "Convergence");
    assert_eq!(
        app.text(".sidebar .entry blockquote"),
        "the value converges at rate O(1/n)"
    );
    assert_eq!(app.text(".sidebar .entry .comment"), "Is this bound tight?");
    // The prose is painted; the formula is marked whole instead.
    assert_eq!(painted(&window, "html-annotator"), 1);
    assert!(
        document
            .query_selector("math[data-html-annotator]")
            .unwrap()
            .is_some()
    );
    // And the frame's own selection is gone, so the highlight shows.
    assert!(window.get_selection().unwrap().unwrap().is_collapsed());
}

#[wasm_bindgen_test]
async fn the_highlight_button_makes_a_plain_highlight() {
    let app = mount();
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    select_text(&window, &document, "alphabet", "finite");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Highlight");
    until("the entry", || app.count(".sidebar .entry") == 1).await;
    assert_eq!(app.text(".sidebar .entry .comment.plain"), "Highlight");
    assert_eq!(app.text(".sidebar .group"), "Setup");
}

#[wasm_bindgen_test]
async fn clicking_a_highlight_opens_its_popover_to_edit_and_delete() {
    let app = mount();
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    select_text(&window, &document, "alphabet", "finite");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Comment");
    until("the editor", || app.has(".overlay.editor")).await;
    app.type_comment("First thought");
    app.press(".overlay.editor", "Save");
    until("the entry", || app.count(".sidebar .entry") == 1).await;

    // A click on the highlighted word opens the popover, and puts the
    // annotation in focus.
    let (x, y) = centre_of(&document, "alphabet");
    release(&document, x, y);
    until("the popover", || app.has(".overlay.popover")).await;
    assert_eq!(app.text(".overlay.popover .comment"), "First thought");
    until("the focus", || {
        painted(&window, "html-annotator-focus") == 1
    })
    .await;

    // Edit from the popover.
    app.press(".overlay.popover", "Edit");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    let area: web_sys::HtmlTextAreaElement = app.find(".overlay.editor textarea").unchecked_into();
    assert_eq!(area.value(), "First thought");
    app.type_comment("Second thought");
    app.press(".overlay.editor", "Save");
    until("the edit", || {
        app.text(".sidebar .entry .comment") == "Second thought"
    })
    .await;

    // Delete asks once, then deletes.
    release(&document, x, y);
    until("the popover", || app.has(".overlay.popover")).await;
    app.press(".overlay.popover", "Delete");
    until("the question", || {
        app.text(".overlay.popover").contains("Confirm delete")
    })
    .await;
    assert_eq!(app.count(".sidebar .entry"), 1);
    app.press(".overlay.popover", "Confirm delete");
    until("the deletion", || app.count(".sidebar .entry") == 0).await;
    assert!(!app.has(".overlay.popover"));
    until("the highlight to go", || {
        painted(&window, "html-annotator") == 0
    })
    .await;
}

#[wasm_bindgen_test]
async fn a_click_off_the_highlights_closes_the_menu() {
    let app = mount();
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    select_text(&window, &document, "alphabet", "finite");
    until("the menu", || app.has(".overlay.menu")).await;
    window
        .get_selection()
        .unwrap()
        .unwrap()
        .remove_all_ranges()
        .unwrap();
    release(&document, 700.0, 500.0);
    until("the menu to close", || !app.has(".overlay")).await;
}

#[wasm_bindgen_test]
async fn the_sidebar_brings_an_annotation_into_focus() {
    let app = mount();
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    select_text(&window, &document, "alphabet", "finite");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Highlight");
    until("the entry", || app.count(".sidebar .entry") == 1).await;
    app.find(".sidebar .entry blockquote")
        .unchecked_into::<HtmlElement>()
        .click();
    until("the focus", || {
        painted(&window, "html-annotator-focus") == 1
    })
    .await;
    // And out of focus again a moment later.
    until("the focus to fade", || {
        painted(&window, "html-annotator-focus") == 0
    })
    .await;
}

#[wasm_bindgen_test]
async fn the_name_in_settings_becomes_the_creator() {
    let app = mount();
    let input: web_sys::HtmlInputElement = app.find(".settings input[name=name]").unchecked_into();
    input.set_value("Renée");
    input.dispatch_event(&event("change")).unwrap();
    until("the name", || app.text(".settings summary") == "Renée").await;

    let (window, document) = app.open("toy.html", DOCUMENT).await;
    select_text(&window, &document, "alphabet", "finite");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Highlight");
    until("the entry", || app.count(".sidebar .entry") == 1).await;
    assert!(app.text(".sidebar .entry .meta").starts_with("Renée · "));

    // Tidy up for the other tests, which share this origin's storage.
    input.set_value("");
    input.dispatch_event(&event("change")).unwrap();
}

#[wasm_bindgen_test]
async fn page_scripts_run_only_when_asked() {
    // The script leaves an element behind. Not text: the body's text would
    // include the script's own source.
    const SCRIPTED: &str = "<!doctype html><html><head><meta charset=utf-8></head>\
        <body><p>static</p><script>var o = document.createElement('output'); \
        o.id = 'ran'; document.body.append(o)</script></body></html>";
    let app = mount();
    let (_, document) = app.open("scripted.html", SCRIPTED).await;
    let sandbox = || {
        app.find("iframe")
            .get_attribute("sandbox")
            .unwrap_or_default()
    };
    assert_eq!(sandbox(), "allow-same-origin");
    assert!(document.get_element_by_id("ran").is_none());

    let toggle: web_sys::HtmlInputElement =
        app.find(".settings input[name=scripts]").unchecked_into();
    toggle.set_checked(true);
    toggle.dispatch_event(&event("change")).unwrap();
    until("the scripted frame", || {
        sandbox().contains("allow-scripts")
            && app
                .frame()
                .is_some_and(|(_, document)| document.get_element_by_id("ran").is_some())
    })
    .await;

    // Back off for the other tests, which share this origin's storage.
    toggle.set_checked(false);
    toggle.dispatch_event(&event("change")).unwrap();
    until("the sandbox again", || sandbox() == "allow-same-origin").await;
}
