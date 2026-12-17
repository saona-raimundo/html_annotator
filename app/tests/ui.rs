//! The interface, driven the way a reader drives it, in a real browser.
//!
//! Each test mounts the whole app, opens a document through its file input,
//! selects text in the frame, presses the app's own buttons and reads the
//! result off the page. Only what a reader cannot do by hand is done by
//! script: the selection is set rather than dragged, and the pointer events
//! are dispatched rather than clicked. Real input was checked in phase 0.

use std::time::Duration;

use html_annotator::{Colour, Span};
use html_annotator_app::dom::Page;
use html_annotator_app::ui::{App, incoming};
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

/// The app, with nothing kept in this browser from earlier tests: since
/// phase 4 it keeps annotations per document, and every test here opens the
/// same one.
///
/// The app of the test before may still have an effect pending, such as
/// keeping its annotations, which runs at the next pause of the event loop:
/// it is let run first, and then forgotten with the rest.
async fn mount() -> Mounted<impl Sized> {
    sleep(Duration::from_millis(50)).await;
    forget_everything();
    mount_again()
}

/// The app, keeping whatever this browser kept: a reader's next visit.
fn mount_again() -> Mounted<impl Sized> {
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
        // The frame shows the previous document until the new one loads:
        // wait for a different one, not for any.
        let before = self.frame().map(|(_, document)| document);
        let bytes = js_sys::Uint8Array::from(html.as_bytes());
        let parts = js_sys::Array::of1(&bytes);
        let file = web_sys::File::new_with_u8_array_sequence(&parts, name).unwrap();
        let transfer = web_sys::DataTransfer::new().unwrap();
        transfer.items().add_with_file(&file).unwrap();
        let input: web_sys::HtmlInputElement = self.find("input[name=files]").unchecked_into();
        input.set_files(transfer.files().as_ref());
        input.dispatch_event(&event("change")).unwrap();
        until("the frame to be read", || {
            self.frame()
                .is_some_and(|(_, document)| Some(&document) != before.as_ref())
        })
        .await;
        self.frame().unwrap()
    }

    /// The frame's window and document, once the app has painted into it.
    fn frame(&self) -> Option<(Window, Document)> {
        let iframe: HtmlIFrameElement = self.root.query_selector("iframe").ok()??.unchecked_into();
        let document = iframe.content_document()?;
        // The painter's stylesheet is the last thing installed on load, after
        // whatever styles the document has of its own.
        let styles = document.query_selector_all("head > style").ok()?;
        let ready = (0..styles.length())
            .filter_map(|i| styles.get(i)?.text_content())
            .any(|css| css.contains("::highlight(html-annotator)"));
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

    /// Click the button labelled `label` inside `within`: by its text, or,
    /// an icon, by its name for assistive technology.
    fn press(&self, within: &str, label: &str) {
        let buttons = self
            .root
            .query_selector_all(&format!("{within} button"))
            .unwrap();
        let button = (0..buttons.length())
            .filter_map(|i| buttons.get(i))
            .find(|b| {
                b.text_content().unwrap_or_default().trim() == label
                    || b.unchecked_ref::<Element>()
                        .get_attribute("aria-label")
                        .as_deref()
                        == Some(label)
            })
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
    select_range(window, document, from, to);
    release(document, 0.0, 0.0);
}

/// Select `from` .. `to` in the frame, and nothing more: no pointer is
/// lifted and no key released, as when touch handles move a selection.
fn select_range(window: &Window, document: &Document, from: &str, to: &str) {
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
    let app = mount().await;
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
    let app = mount().await;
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
    let app = mount().await;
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
    let app = mount().await;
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
    let app = mount().await;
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
    let app = mount().await;
    let input: web_sys::HtmlInputElement = app.find(".identity input[name=name]").unchecked_into();
    input.set_value("Renée");
    input.dispatch_event(&event("change")).unwrap();
    until("the name", || {
        app.find(".identity summary")
            .get_attribute("title")
            .as_deref()
            == Some("Renée")
    })
    .await;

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
    let app = mount().await;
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

#[wasm_bindgen_test]
async fn what_page_scripts_change_later_is_read_again() {
    // A page that adds a section in front of everything when told to, as a
    // page's own script might once it has fetched something.
    const LATER: &str = "<!doctype html><html><head><meta charset=utf-8></head>\
        <body><p>The original paragraph stays.</p><script>\
        addEventListener('message', function () {\
            var h = document.createElement('h2'); h.textContent = 'Added section';\
            var p = document.createElement('p'); p.textContent = 'Added later by a script.';\
            document.body.prepend(h, p);\
        })</script></body></html>";
    let app = mount().await;
    let toggle: web_sys::HtmlInputElement =
        app.find(".settings input[name=scripts]").unchecked_into();
    toggle.set_checked(true);
    toggle.dispatch_event(&event("change")).unwrap();
    let (window, document) = app.open("later.html", LATER).await;

    // A highlight made before the change, and a comment being written.
    select_text(&window, &document, "original", "paragraph");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Highlight");
    until("the highlight", || app.count(".sidebar .entry") == 1).await;
    assert!(!app.has(".sidebar .group"));
    select_text(&window, &document, "stays", "stays");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Comment");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    app.type_comment("Still here.");

    window
        .post_message(&JsValue::from_str("grow"), "*")
        .unwrap();
    // Read again: the highlight now falls under the new heading.
    until("the new heading", || {
        app.has(".sidebar .group") && app.text(".sidebar .group") == "Added section"
    })
    .await;

    // Saved, the comment lands on the text it was begun on, not on whatever
    // now has its old offsets (checked below with the rest).
    app.press(".overlay.editor", "Save");
    until("the comment", || app.count(".sidebar .entry") == 2).await;

    // And what the script added can be annotated like the rest.
    until("a menu on the added text", || {
        select_text(&window, &document, "Added later", "script.");
        app.has(".overlay.menu")
    })
    .await;
    app.press(".overlay.menu", "Highlight");
    until("the third", || app.count(".sidebar .entry") == 3).await;
    let quotes = app
        .root
        .query_selector_all(".sidebar .entry blockquote")
        .unwrap();
    let quotes: Vec<String> = (0..quotes.length())
        .filter_map(|i| quotes.get(i)?.text_content())
        .collect();
    assert_eq!(
        quotes,
        ["Added later by a script.", "original paragraph", "stays"]
    );
    assert_eq!(app.count(".sidebar .group"), 1);
    assert_eq!(painted(&window, "html-annotator"), 3);

    // Back off for the other tests, which share this origin's storage.
    toggle.set_checked(false);
    toggle.dispatch_event(&event("change")).unwrap();
    until("the frame without scripts", || {
        app.find("iframe").get_attribute("sandbox").as_deref() == Some("allow-same-origin")
    })
    .await;
}

// ------------------------------------------------------- phase 4: files

/// What the app hands the browser to download, captured instead: the
/// anchor's `click` is wrapped so that the blob is read before the app
/// revokes its URL.
fn capture_downloads() {
    js_sys::Function::new_no_args(
        "if (!window.__downloads) {
            window.__downloads = [];
            const click = HTMLAnchorElement.prototype.click;
            HTMLAnchorElement.prototype.click = function () {
                if (this.download && this.href.startsWith('blob:')) {
                    const request = new XMLHttpRequest();
                    request.open('GET', this.href, false);
                    request.send();
                    window.__downloads.push([this.download, request.responseText]);
                } else {
                    click.call(this);
                }
            };
        }
        window.__downloads.length = 0;",
    )
    .call0(&JsValue::NULL)
    .unwrap();
}

/// The last download: its file name and text.
fn last_download() -> Option<(String, String)> {
    let window: JsValue = web_sys::window()?.into();
    let downloads = js_sys::Reflect::get(&window, &JsValue::from_str("__downloads")).ok()?;
    let downloads: js_sys::Array = downloads.dyn_into().ok()?;
    let last: js_sys::Array = downloads.at(-1).dyn_into().ok()?;
    Some((last.get(0).as_string()?, last.get(1).as_string()?))
}

/// Import `text` through the app's Import input, as a file named `name`.
fn import(app: &Mounted<impl Sized>, name: &str, text: &str) {
    let bytes = js_sys::Uint8Array::from(text.as_bytes());
    let file =
        web_sys::File::new_with_u8_array_sequence(&js_sys::Array::of1(&bytes), name).unwrap();
    let transfer = web_sys::DataTransfer::new().unwrap();
    transfer.items().add_with_file(&file).unwrap();
    let input: web_sys::HtmlInputElement = app.find("input[name=files]").unchecked_into();
    input.set_files(transfer.files().as_ref());
    input.dispatch_event(&event("change")).unwrap();
}

/// Forget what this origin's storage keeps, so tests do not see each other:
/// annotations, how the sidebar was laid out, the colour picked last and
/// the instructions for an LLM.
fn forget_everything() {
    let storage = web_sys::window().unwrap().local_storage().unwrap().unwrap();
    let keys: Vec<String> = (0..storage.length().unwrap())
        .filter_map(|i| storage.key(i).unwrap())
        .filter(|key| {
            key.starts_with("html-annotator/annotations/")
                || key.starts_with("html-annotator/sidebar")
                || key == "html-annotator/colour"
                || key == "html-annotator/llm-instructions"
        })
        .collect();
    for key in keys {
        storage.remove_item(&key).unwrap();
    }
}

/// Comment on `from` .. `to` through the menu and the editor.
async fn comment_on(
    app: &Mounted<impl Sized>,
    window: &Window,
    document: &Document,
    from: &str,
    to: &str,
    comment: &str,
) {
    let before = app.count(".sidebar .entry");
    select_text(window, document, from, to);
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Comment");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    app.type_comment(comment);
    app.press(".overlay.editor", "Save");
    until("the entry", || app.count(".sidebar .entry") == before + 1).await;
}

#[wasm_bindgen_test]
async fn an_export_imports_into_a_fresh_app() {
    capture_downloads();
    let exported = {
        let app = mount().await;
        let (window, document) = app.open("toy.html", DOCUMENT).await;
        comment_on(
            &app,
            &window,
            &document,
            "the value converges",
            "O(1",
            "Tight?",
        )
        .await;
        comment_on(&app, &window, &document, "alphabet", "finite", "Which one?").await;
        app.press(".export", "W3C annotations (.jsonld)");
        let (name, text) = last_download().expect("a download");
        assert_eq!(name, "toy.annotations.jsonld");
        text
    };
    let value: serde_json::Value = serde_json::from_str(&exported).unwrap();
    assert_eq!(value["type"], "AnnotationCollection");
    assert_eq!(value["label"], "Annotations on «Toy report»");
    assert_eq!(value["total"], 2);
    // In reading order: the alphabet comes before the convergence.
    assert_eq!(value["first"]["items"][0]["body"]["value"], "Which one?");

    forget_everything();
    let app = mount().await;
    app.open("toy.html", DOCUMENT).await;
    assert_eq!(app.count(".sidebar .entry"), 0);
    import(&app, "toy.annotations.jsonld", &exported);
    until("the imported entries", || app.count(".sidebar .entry") == 2).await;
    assert!(
        app.text(".notice")
            .contains("Imported 2 annotations from toy.annotations.jsonld: 2 new.")
    );
    // Importing the same file again changes nothing.
    import(&app, "toy.annotations.jsonld", &exported);
    until("the second notice", || {
        app.text(".notice").contains("2 already here")
    })
    .await;
    assert_eq!(app.count(".sidebar .entry"), 2);
    forget_everything();
}

#[wasm_bindgen_test]
async fn the_markdown_export_writes_formulas_as_tex() {
    capture_downloads();
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(
        &app,
        &window,
        &document,
        "the value converges",
        "O(1",
        "Tight?",
    )
    .await;
    app.press(".export", "Markdown (.md)");
    let (name, text) = last_download().expect("a download");
    assert_eq!(name, "toy.annotations.md");
    assert!(
        text.starts_with("# Annotations — Toy report\n1 annotation · exported "),
        "{text}"
    );
    assert!(text.contains("\n## Convergence\n"), "{text}");
    // This document's MathML carries no TeX of its own, so the formula is
    // written as TeX made from its MathML; the fixtures check Quarto's own.
    assert!(
        text.contains("\n> the value converges at rate $O(1/n)$\n"),
        "{text}"
    );
    assert!(text.contains("\nTight? — "), "{text}");
    forget_everything();
}

/// Paste `text` on `target` as the browser delivers a paste, and say
/// whether the app took it. The text is set on the event itself: browsers
/// keep the data of a paste event made by a page's script from its
/// listeners, as Firefox does.
fn paste_on(target: &web_sys::EventTarget, text: &str) -> bool {
    js_sys::Function::new_with_args(
        "target, text",
        "const data = new DataTransfer();
        data.setData('text/plain', text);
        const event = new ClipboardEvent('paste', {bubbles: true, cancelable: true});
        Object.defineProperty(event, 'clipboardData', {value: data});
        target.dispatchEvent(event);
        return event.defaultPrevented;",
    )
    .call2(&JsValue::NULL, target, &JsValue::from_str(text))
    .unwrap()
    .as_bool()
    .unwrap()
}

/// What the notice says, or nothing when there is none.
fn notice(app: &Mounted<impl Sized>) -> String {
    if app.has(".notice") {
        app.text(".notice")
    } else {
        String::new()
    }
}

/// The replies the export for an LLM asks for, as JSON.
fn template(export: &str) -> serde_json::Value {
    let start = export.rfind("```json\n").expect("a template") + "```json\n".len();
    let end = start + export[start..].find("\n```").expect("its end");
    serde_json::from_str(&export[start..end]).expect("JSON")
}

#[wasm_bindgen_test]
async fn the_export_for_an_llm_marks_the_question_and_the_answer_is_pasted_back() {
    capture_downloads();
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(
        &app,
        &window,
        &document,
        "the value converges",
        "O(1",
        "Tight?",
    )
    .await;
    app.press(".export", "For an LLM (.md)");
    let (name, text) = last_download().expect("a download");
    assert_eq!(name, "toy.llm.md");
    assert!(
        text.starts_with(
            "<document title=\"Toy report\">\n\
             ## Setup\n\n\
             Let the alphabet be finite.\n\n\
             ## Convergence\n\n\
             Under assumption A2, <mark id=\"q1\">the value converges at rate $O(1/n)$</mark>. \
             This follows.\n\
             </document>\n\n<threads>\n<thread id=\"q1\" annotation=\"urn:uuid:"
        ),
        "{text}"
    );
    assert!(
        text.contains("<quote>the value converges at rate $O(1/n)$</quote>\n<comment date=\""),
        "{text}"
    );
    assert!(text.contains(">Tight?</comment>\n</thread>\n</threads>\n\n<instructions>\n"));
    assert!(text.contains(html_annotator::llm::INSTRUCTIONS));
    until("the notice", || {
        notice(&app).contains("The export for an LLM is saved: 1 thread, 1 awaits a reply.")
    })
    .await;

    // A model's answer, as models write it: in a code block, after a word.
    let mut replies = template(&text);
    replies[0]["body"]["value"] = serde_json::json!("Yes: the variance is $\\frac{1}{n}$.");
    let answer = format!("Here it is:\n```json\n{replies:#}\n```\n");
    assert!(paste_on(&host().body().unwrap(), &answer));
    // In Markdown, as the export asks for: its formula is shown as one.
    until("the reply", || {
        app.has(".sidebar .reply .comment math mfrac")
            && app
                .text(".sidebar .reply .comment")
                .starts_with("Yes: the variance is ")
    })
    .await;
    until("the notice of the import", || {
        notice(&app).contains("Imported 1 annotation from the pasted text: 1 new.")
    })
    .await;
    assert!(
        app.text(".sidebar .reply").contains("LLM"),
        "{}",
        app.text(".sidebar")
    );
    // A paste is one step to undo, as an import is.
    tip_is(&app, "Undo", "Undo the pasted annotations (Ctrl+Z)").await;
    click(history_button(&app, "Undo"));
    until("the reply undone", || !app.has(".sidebar .reply")).await;
    click(history_button(&app, "Redo"));
    until("the reply again", || app.has(".sidebar .reply")).await;

    // Pasted in the document, the same answer is already here.
    assert!(paste_on(&document.body().unwrap(), &answer));
    until("the second notice", || {
        notice(&app).contains("1 already here")
    })
    .await;

    // Under the id of the question it answers, a reply would replace it.
    let question = replies[0]["target"].clone();
    replies[0]["id"] = question;
    assert!(paste_on(&host().body().unwrap(), &replies.to_string()));
    until("the refusal", || notice(&app).contains("1 refused")).await;
    assert!(app.text(".sidebar").contains("Tight?"));

    // A reply the model left blank says nothing, and is left out.
    assert!(paste_on(
        &host().body().unwrap(),
        &template(&text).to_string()
    ));
    until("the blank reply", || {
        notice(&app).contains("1 empty, left out")
    })
    .await;

    // TeX whose backslashes JSON took: \f of \frac became a form feed.
    let mut mangled = template(&text);
    mangled[0]["id"] = serde_json::json!("urn:uuid:00000000-0000-4000-8000-000000000001");
    mangled[0]["body"]["value"] = serde_json::json!("It falls as \u{c}rac{1}{n}.");
    assert!(paste_on(&host().body().unwrap(), &mangled.to_string()));
    until("the warning", || {
        notice(&app).contains("1 new. One holds control characters")
    })
    .await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn the_export_for_an_llm_is_copied_too() {
    // The clipboard is the test's: a page's script may write to the real one
    // only after a gesture of the reader's.
    js_sys::Function::new_no_args(
        "window.__copied = null;
        Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {
            writeText: text => { window.__copied = text; return Promise.resolve(); },
        }});",
    )
    .call0(&JsValue::NULL)
    .unwrap();
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(
        &app,
        &window,
        &document,
        "the value converges",
        "O(1",
        "Tight?",
    )
    .await;
    app.press(".export", "Copy for an LLM");
    until("the notice", || {
        notice(&app)
            .contains("The export for an LLM is on the clipboard: 1 thread, 1 awaits a reply.")
    })
    .await;
    let copied = js_sys::Reflect::get(&web_sys::window().unwrap(), &JsValue::from_str("__copied"))
        .unwrap()
        .as_string()
        .expect("the copied text");
    assert!(
        copied.starts_with("<document title=\"Toy report\">\n"),
        "{copied}"
    );
    assert!(
        copied.contains("<mark id=\"q1\">the value converges"),
        "{copied}"
    );
    js_sys::Function::new_no_args("delete navigator.clipboard;")
        .call0(&JsValue::NULL)
        .unwrap();
    forget_everything();
}

#[wasm_bindgen_test]
async fn text_pasted_into_a_field_is_the_field_s_and_needs_a_document() {
    let app = mount().await;
    assert!(paste_on(&host().body().unwrap(), "[]"));
    until("the notice", || {
        notice(&app).contains("Open the document the pasted annotations are about first.")
    })
    .await;
    // Opening the document puts the notice away.
    app.open("toy.html", DOCUMENT).await;
    until("the notice to go", || !app.has(".notice")).await;
    assert!(!paste_on(&app.find("input[name=name]"), "[]"));
    sleep(Duration::from_millis(100)).await;
    assert!(!app.has(".notice"), "{}", notice(&app));
    forget_everything();
}

#[wasm_bindgen_test]
async fn the_instructions_for_an_llm_are_the_reader_s_until_the_default_is_restored() {
    capture_downloads();
    let key = "html-annotator/llm-instructions";
    let storage = web_sys::window().unwrap().local_storage().unwrap().unwrap();
    {
        let app = mount().await;
        app.open("toy.html", DOCUMENT).await;
        let area: web_sys::HtmlTextAreaElement =
            app.find("textarea[name=llm-instructions]").unchecked_into();
        assert_eq!(area.value(), html_annotator::llm::INSTRUCTIONS);
        area.set_value("Responde en español.");
        area.dispatch_event(&event("change")).unwrap();
        app.press(".export", "For an LLM (.md)");
        let (_, text) = last_download().expect("a download");
        assert!(
            text.ends_with(
                "</threads>\n\n<instructions>\nResponde en español.\n\n```json\n[]\n```\n</instructions>\n"
            ),
            "{text}"
        );
        assert_eq!(
            storage.get_item(key).unwrap().as_deref(),
            Some("Responde en español.")
        );
    }
    // The reader's next visit.
    sleep(Duration::from_millis(50)).await;
    let app = mount_again();
    let area: web_sys::HtmlTextAreaElement =
        app.find("textarea[name=llm-instructions]").unchecked_into();
    until("the instructions kept", || {
        area.value() == "Responde en español."
    })
    .await;
    let restore = || -> web_sys::HtmlButtonElement {
        let buttons = app.root.query_selector_all(".settings button").unwrap();
        (0..buttons.length())
            .filter_map(|i| buttons.get(i))
            .find(|b| {
                b.text_content().unwrap_or_default().trim() == "Restore the default instructions"
            })
            .expect("the button to restore the default")
            .unchecked_into()
    };
    assert!(!restore().disabled());
    restore().click();
    until("the default", || {
        area.value() == html_annotator::llm::INSTRUCTIONS
    })
    .await;
    assert_eq!(storage.get_item(key).unwrap(), None);
    until("the button to be disabled", || restore().disabled()).await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn what_cannot_be_anchored_or_read_is_reported_not_dropped() {
    let app = mount().await;
    app.open("toy.html", DOCUMENT).await;
    let file = serde_json::json!([
        {
            "id": "urn:uuid:gone",
            "type": "Annotation",
            "bodyValue": "About a sentence that was cut.",
            "target": {
                "source": "ni:///sha-256;older",
                "selector": {"type": "TextQuoteSelector", "exact": "a sentence that is no longer here"}
            }
        },
        {
            "id": "urn:uuid:elsewhere",
            "type": "Annotation",
            "bodyValue": "Made on the published copy.",
            "target": {
                "source": "https://example.org/toy.html",
                "selector": {"type": "TextQuoteSelector", "exact": "Let the alphabet be finite."}
            }
        },
        "http://example.org/a-reference"
    ]);
    import(&app, "collaborator.jsonld", &file.to_string());
    until("the entries", || app.count(".sidebar .entry") == 2).await;
    let notice = app.text(".notice");
    assert!(notice.contains("Imported 2 annotations"), "{notice}");
    assert!(
        notice.contains("1 could not be read: /2: http://example.org/a-reference is a reference"),
        "{notice}"
    );
    // Found by its quote, and flagged as made on another version.
    assert!(
        app.text(".sidebar .entries .entry .meta")
            .contains("other version")
    );
    // Not found at all: listed apart, with what it said.
    assert!(app.text(".sidebar h3").starts_with("Unanchored (1)"));
    assert!(
        app.text(".sidebar .entry.unanchored")
            .contains("a sentence that is no longer here")
    );
    assert!(
        app.text(".sidebar .entry.unanchored")
            .contains("About a sentence that was cut.")
    );
    forget_everything();
}

#[wasm_bindgen_test]
async fn annotations_are_kept_in_this_browser_for_their_document() {
    {
        let app = mount().await;
        let (window, document) = app.open("toy.html", DOCUMENT).await;
        comment_on(&app, &window, &document, "alphabet", "finite", "Kept").await;
    }
    // A new visit, the same file: the comment is back.
    {
        let app = mount_again();
        app.open("toy.html", DOCUMENT).await;
        until("the kept entry", || app.count(".sidebar .entry") == 1).await;
        assert_eq!(app.text(".sidebar .entry .comment"), "Kept");
        // Another document has nothing kept.
        app.open("other.html", "<!doctype html><p>Something else.</p>")
            .await;
        assert_eq!(app.count(".sidebar .entry"), 0);
        // Back to the first, then forget it.
        app.open("toy.html", DOCUMENT).await;
        until("the kept entry", || app.count(".sidebar .entry") == 1).await;
        app.press(".settings", "Forget this document's annotations");
    }
    let app = mount_again();
    app.open("toy.html", DOCUMENT).await;
    sleep(Duration::from_millis(200)).await;
    assert_eq!(app.count(".sidebar .entry"), 0);
    forget_everything();
}

/// A file that declares no canonical URL is named by the hash of its bytes,
/// as the specification settles it, not of its text: two files that read
/// the same are two documents, each with annotations of its own.
#[wasm_bindgen_test]
async fn a_file_is_named_by_the_hash_of_its_bytes() {
    capture_downloads();
    let app = mount().await;
    let mut seen = Vec::new();
    for html in [
        "<!doctype html><p>The same text in two files.</p>",
        "<!doctype html><p class=\"other\">The same text in two files.</p>",
    ] {
        let (window, document) = app.open("same.html", html).await;
        assert_eq!(app.count(".sidebar .entry"), 0);
        comment_on(&app, &window, &document, "same", "files", "Here").await;
        app.press(".export", "W3C annotations (.jsonld)");
        let (_, exported) = last_download().expect("a download");
        let exported: serde_json::Value = serde_json::from_str(&exported).unwrap();
        let source = exported["first"]["items"][0]["target"]["source"].clone();
        assert_eq!(source, html_annotator::ni::sha256(html.as_bytes()));
        let text = Page::read(&document)
            .unwrap()
            .projection
            .as_str()
            .to_string();
        seen.push((text, source));
    }
    assert_eq!(seen[0].0, seen[1].0, "the two files read the same");
    assert_ne!(seen[0].1, seen[1].1);
    forget_everything();
}

#[wasm_bindgen_test]
async fn an_annotation_whose_text_changed_is_found_approximately() {
    let app = mount().await;
    app.open("toy.html", DOCUMENT).await;
    let file = serde_json::json!({
        "id": "urn:uuid:typo",
        "type": "Annotation",
        "bodyValue": "Made before the typo was fixed.",
        "target": {
            "source": "ni:///sha-256;older",
            "selector": {"type": "TextQuoteSelector", "exact": "Let the alphebat be finite."}
        }
    });
    import(&app, "older.jsonld", &file.to_string());
    until("the entry", || app.count(".sidebar .entry") == 1).await;
    assert_eq!(app.count(".sidebar .entry.unanchored"), 0);
    let meta = app.text(".sidebar .entry .meta");
    assert!(meta.contains("found approximately"), "{meta}");
    assert_eq!(
        app.text(".sidebar .entry blockquote"),
        "Let the alphabet be finite."
    );
}

#[wasm_bindgen_test]
async fn a_document_saved_with_its_annotations_brings_them_back() {
    capture_downloads();
    let saved = {
        let app = mount().await;
        let (window, document) = app.open("toy.html", DOCUMENT).await;
        comment_on(
            &app,
            &window,
            &document,
            "alphabet",
            "finite",
            "Carried inside",
        )
        .await;
        app.press(".export", "HTML with annotations (.html)");
        let (name, html) = last_download().expect("a download");
        assert_eq!(name, "toy.annotated.html");
        html
    };
    assert!(saved.contains("<script type=\"application/ld+json\" id=\"html-annotator\">"));

    // A fresh app with nothing kept: the file alone brings them back.
    let app = mount().await;
    let (_, document) = app.open("toy.annotated.html", &saved).await;
    until("the carried entry", || app.count(".sidebar .entry") == 1).await;
    assert_eq!(app.text(".sidebar .entry .comment"), "Carried inside");
    // The same document as before: its hash did not change, so nothing is
    // flagged as made on another version.
    assert!(!app.text(".sidebar .entry .meta").contains("other version"));
    // And the block is not part of what the frame shows.
    assert!(
        document
            .query_selector("script#html-annotator")
            .unwrap()
            .is_none()
    );
}

#[wasm_bindgen_test]
async fn a_document_opened_again_is_read_again() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(&app, &window, &document, "alphabet", "finite", "Before").await;

    // The same file picked again: the same text for the frame, which must
    // still be read anew, its annotations brought back, and listened to.
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    until("the kept entry", || app.count(".sidebar .entry") == 1).await;
    comment_on(
        &app,
        &window,
        &document,
        "value converges",
        "converges",
        "After",
    )
    .await;
    assert_eq!(app.count(".sidebar .entry"), 2);
    forget_everything();
}

#[wasm_bindgen_test]
async fn the_open_document_saved_with_its_annotations_opens_with_them() {
    capture_downloads();
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(&app, &window, &document, "alphabet", "finite", "Carried").await;
    app.press(".export", "HTML with annotations (.html)");
    let (_, saved) = last_download().expect("a download");

    // Opened over the document it was saved from: without its block, the
    // same text. Its annotations are listed, and can be edited from the page.
    let (_, document) = app.open("toy.annotated.html", &saved).await;
    until("the carried entry", || app.count(".sidebar .entry") == 1).await;
    assert_eq!(app.text(".sidebar .entry .comment"), "Carried");
    let (x, y) = centre_of(&document, "alphabet");
    release(&document, x, y);
    until("the popover", || app.has(".overlay.popover")).await;
    app.press(".overlay.popover", "Edit");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    app.type_comment("Edited after opening it again");
    app.press(".overlay.editor", "Save");
    until("the edit", || {
        app.text(".sidebar .entry .comment") == "Edited after opening it again"
    })
    .await;
    forget_everything();
}

/// The bundled sample, Quarto's MathML, the document part of a formula was
/// first selected in.
const QUARTO: &str = include_str!("../../tests/quarto/producers/quarto-1.8.27.html");

#[wasm_bindgen_test]
async fn part_of_a_display_formula_is_annotated_and_exported_as_tex() {
    capture_downloads();
    let app = mount().await;
    let (window, document) = app.open("quarto-1.8.27.html", QUARTO).await;

    // The summand of the first formula, 1{X_i = a}, and none of the rest.
    select_text(&window, &document, "𝟏{X", "=a}");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Comment");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    assert_eq!(app.text(".overlay.editor blockquote"), "𝟏{Xi=a}");
    app.type_comment("Only the summand.");
    app.press(".overlay.editor", "Save");
    until("the entry", || app.count(".sidebar .entry") == 1).await;
    assert_eq!(app.text(".sidebar .entry blockquote"), "𝟏{Xi=a}");

    // Marked on what it covers, each of 𝟏 { X_i = a } once: not the formula.
    let formula = document
        .query_selector("math[display=block]")
        .unwrap()
        .unwrap();
    assert!(!formula.has_attribute("data-html-annotator"));
    let marked = formula.query_selector_all("[data-html-annotator]").unwrap();
    assert_eq!(marked.length(), 6);

    // And exported as the TeX of that part alone, inline.
    app.press(".export", "Markdown (.md)");
    let (_, text) = last_download().expect("a download");
    assert!(text.contains("\n> $\\mathbf{1}\\{X_{i}=a\\}$\n"), "{text}");
    forget_everything();
}

/// Highlight `from` .. `to` through the menu.
async fn highlight(
    app: &Mounted<impl Sized>,
    window: &Window,
    document: &Document,
    from: &str,
    to: &str,
) {
    let before = app.count(".sidebar .entry");
    select_text(window, document, from, to);
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Highlight");
    until("the entry", || app.count(".sidebar .entry") == before + 1).await;
}

#[wasm_bindgen_test]
async fn an_annotation_inside_another_shows_darker() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;

    // A sentence, then a word inside it: the word in the second shade, the
    // sentence on either side of it in the first.
    highlight(&app, &window, &document, "Let the", "finite.").await;
    highlight(&app, &window, &document, "alphabet", "alphabet").await;
    assert_eq!(painted(&window, "html-annotator-2"), 1);
    assert_eq!(painted(&window, "html-annotator"), 2);

    // A formula, then a part of it: the part in the second shade.
    highlight(&app, &window, &document, "O(1/n)", "O(1/n)").await;
    highlight(&app, &window, &document, "1/n", "1/n").await;
    let formula = document.query_selector("math").unwrap().unwrap();
    assert_eq!(formula.get_attribute("data-html-annotator"), None);
    let marks = formula.query_selector_all("[data-html-annotator]").unwrap();
    let shades: Vec<(String, String)> = (0..marks.length())
        .map(|i| {
            let mark: Element = marks.get(i).unwrap().unchecked_into();
            (
                mark.text_content().unwrap_or_default(),
                mark.get_attribute("data-html-annotator")
                    .unwrap_or_default(),
            )
        })
        .collect();
    let expected = [
        ("O", "1"),
        ("(", "1"),
        ("1", "2"),
        ("/", "2"),
        ("n", "2"),
        (")", "1"),
    ];
    assert_eq!(
        shades,
        expected.map(|(text, shade)| (text.to_string(), shade.to_string()))
    );
    forget_everything();
}

// --------------------------------------------------------------- the bar

/// Press the pointer on `target`, as the start of a click.
fn press_on(target: &web_sys::EventTarget) {
    let init = web_sys::PointerEventInit::new();
    init.set_bubbles(true);
    init.set_pointer_id(1);
    let event = web_sys::PointerEvent::new_with_event_init_dict("pointerdown", &init).unwrap();
    target.dispatch_event(&event).unwrap();
}

fn is_open(app: &Mounted<impl Sized>, menu: &str) -> bool {
    app.find(&format!("details.{menu}")).has_attribute("open")
}

/// Open the menu `menu` of the bar, as a click on its icon does.
fn open_menu(app: &Mounted<impl Sized>, menu: &str) {
    let summary = app.find(&format!("details.{menu} > summary"));
    press_on(&summary);
    summary.unchecked_into::<HtmlElement>().click();
    assert!(is_open(app, menu), "{menu} did not open");
}

#[wasm_bindgen_test]
async fn the_sidebar_the_settings_and_who_you_are_are_icons() {
    let app = mount().await;
    // Three icons alone, each named for assistive technology.
    for (control, label) in [
        (".sidebar-toggle", "Annotations"),
        ("details.settings > summary", "Settings"),
        ("details.identity > summary", "Who you are"),
    ] {
        let element = app.find(control);
        assert_eq!(element.get_attribute("aria-label").as_deref(), Some(label));
        assert!(
            element.query_selector("svg.icon").unwrap().is_some(),
            "{control}"
        );
        assert_eq!(
            element.text_content().unwrap_or_default().trim(),
            "",
            "{control}"
        );
    }
    // Who you are, apart from how the app treats documents.
    let identity = app.find("details.identity .panel");
    let settings = app.find("details.settings .panel");
    for field in ["input[name=name]", "input[name=iri]"] {
        assert!(identity.query_selector(field).unwrap().is_some(), "{field}");
        assert!(settings.query_selector(field).unwrap().is_none(), "{field}");
    }
    for field in ["input[name=scripts]", "input[name=autosave]"] {
        assert!(settings.query_selector(field).unwrap().is_some(), "{field}");
        assert!(identity.query_selector(field).unwrap().is_none(), "{field}");
    }
    assert!(
        settings
            .text_content()
            .unwrap_or_default()
            .contains("Forget this document's annotations")
    );
    // The sidebar's icon is filled while it shows, and empty once hidden.
    let fill = || {
        app.find(".sidebar-toggle .fill")
            .get_attribute("visibility")
            .unwrap_or_default()
    };
    assert_eq!(fill(), "visible");
    app.find(".sidebar-toggle")
        .unchecked_into::<HtmlElement>()
        .click();
    until("the empty panel", || fill() == "hidden").await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn a_menu_closes_when_the_reader_goes_elsewhere() {
    let app = mount().await;
    let (_, document) = app.open("toy.html", DOCUMENT).await;

    // A press inside it leaves it open.
    open_menu(&app, "identity");
    press_on(&app.find("details.identity input[name=name]"));
    assert!(is_open(&app, "identity"));
    // A press back in the document closes it, as after typing a name.
    press_on(&document);
    assert!(!is_open(&app, "identity"));
    // Opening another closes the first.
    open_menu(&app, "settings");
    open_menu(&app, "identity");
    assert!(!is_open(&app, "settings"));
    // A press on the sidebar closes it.
    press_on(&app.find(".sidebar"));
    assert!(!is_open(&app, "identity"));
    // So does Escape, and the focus moving away, as on a keyboard.
    open_menu(&app, "settings");
    let init = web_sys::KeyboardEventInit::new();
    init.set_bubbles(true);
    init.set_key("Escape");
    let escape =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    app.find("main").dispatch_event(&escape).unwrap();
    assert!(!is_open(&app, "settings"));
    open_menu(&app, "export");
    app.find(".sidebar-toggle")
        .dispatch_event(&event("focusin"))
        .unwrap();
    assert!(!is_open(&app, "export"));
}

// --------------------------------------------- what comes in, what goes out

/// Files as the browser hands them over: each a name, a type and a text.
fn files_of(files: &[(&str, &str, &str)]) -> web_sys::DataTransfer {
    let transfer = web_sys::DataTransfer::new().unwrap();
    for (name, kind, content) in files {
        let bytes = js_sys::Uint8Array::from(content.as_bytes());
        let options = web_sys::FilePropertyBag::new();
        options.set_type(kind);
        let file = web_sys::File::new_with_u8_array_sequence_and_options(
            &js_sys::Array::of1(&bytes),
            name,
            &options,
        )
        .unwrap();
        transfer.items().add_with_file(&file).unwrap();
    }
    transfer
}

/// Pick `files` under + › *Files…*.
fn pick_files(app: &Mounted<impl Sized>, files: &[(&str, &str, &str)]) {
    let transfer = files_of(files);
    let input: web_sys::HtmlInputElement = app.find("input[name=files]").unchecked_into();
    input.set_files(transfer.files().as_ref());
    input.dispatch_event(&event("change")).unwrap();
}

/// Drop `transfer` on `target`, as a drag from the desktop ends there;
/// whether the app took it.
fn drop_on(target: &web_sys::EventTarget, transfer: &web_sys::DataTransfer) -> bool {
    let init = web_sys::DragEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_data_transfer(Some(transfer));
    let event = web_sys::DragEvent::new_with_event_init_dict("drop", &init).unwrap();
    target.dispatch_event(&event).unwrap();
    event.default_prevented()
}

/// One annotation on `exact`, made on another copy of its document.
fn annotation_on(exact: &str) -> String {
    serde_json::json!({
        "id": "urn:uuid:sent",
        "type": "Annotation",
        "bodyValue": "Sent along.",
        "target": {
            "source": "ni:///sha-256;elsewhere",
            "selector": {"type": "TextQuoteSelector", "exact": exact}
        }
    })
    .to_string()
}

#[wasm_bindgen_test]
async fn one_plus_takes_everything_in_and_one_icon_exports() {
    let app = mount().await;
    // Where Open…, Open folder…, Sample, Import… and Export were: two icons.
    let controls = app
        .root
        .query_selector_all(".bar > :is(button, label), .bar > details > summary")
        .unwrap();
    let labels: Vec<String> = (0..controls.length())
        .filter_map(|i| controls.get(i)?.text_content())
        .map(|label| label.trim().to_string())
        .collect();
    for gone in ["Open…", "Open folder…", "Sample", "Import…", "Export"] {
        assert!(
            !labels.iter().any(|label| label == gone),
            "{gone} is still in the bar"
        );
    }
    for (menu, label) in [("details.add", "Open"), ("details.export", "Export")] {
        let summary = app.find(&format!("{menu} > summary"));
        assert_eq!(summary.get_attribute("aria-label").as_deref(), Some(label));
        assert!(
            summary.query_selector("svg.icon").unwrap().is_some(),
            "{menu}"
        );
    }
    let items = app
        .root
        .query_selector_all("details.add .panel button")
        .unwrap();
    let items: Vec<String> = (0..items.length())
        .filter_map(|i| items.get(i)?.text_content())
        .collect();
    assert_eq!(items, ["Files…", "Folder…", "Sample"]);
    // Nothing to export before a document is open.
    assert!(app.find("details.export").class_list().contains("disabled"));
    // The sample is fetched from beside the app, which the test runner does
    // not serve: its notice shows that *Sample* went for it.
    open_menu(&app, "add");
    app.press("details.add", "Sample");
    assert!(!is_open(&app, "add"));
    until("the sample asked for", || {
        app.has(".notice") && app.text(".notice").contains("samples/quarto-1.8.27.html")
    })
    .await;
    app.open("toy.html", DOCUMENT).await;
    assert!(!app.find("details.export").class_list().contains("disabled"));
}

#[wasm_bindgen_test]
async fn a_document_and_its_annotations_come_in_together() {
    let app = mount().await;
    pick_files(
        &app,
        &[
            (
                "notes.jsonld",
                "application/ld+json",
                &annotation_on("Let the alphabet be finite."),
            ),
            ("toy.html", "text/html", DOCUMENT),
        ],
    );
    until("the document", || app.frame().is_some()).await;
    until("its annotation", || app.count(".sidebar .entry") == 1).await;
    assert_eq!(app.text(".sidebar .entry .comment"), "Sent along.");
    forget_everything();
}

#[wasm_bindgen_test]
async fn annotations_alone_need_a_document_to_go_into() {
    let app = mount().await;
    pick_files(
        &app,
        &[(
            "notes.jsonld",
            "application/ld+json",
            &annotation_on("finite"),
        )],
    );
    until("the notice", || {
        app.has(".notice")
            && app
                .text(".notice")
                .contains("notes.jsonld holds annotations. Open the document they are about")
    })
    .await;
    assert!(app.frame().is_none());
    // What is neither is said to be so, and left alone.
    pick_files(&app, &[("notes.txt", "text/plain", "Some words.")]);
    until("the notice", || {
        app.text(".notice")
            .contains("notes.txt is neither an HTML document nor annotations")
    })
    .await;
    // With a document open, they go into it.
    app.open("toy.html", DOCUMENT).await;
    pick_files(
        &app,
        &[(
            "notes.jsonld",
            "application/ld+json",
            &annotation_on("finite"),
        )],
    );
    until("the annotation", || app.count(".sidebar .entry") == 1).await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn a_document_picked_with_other_files_opens_as_their_folder() {
    const FLAT: &str = "<!doctype html><html><head><meta charset=utf-8><title>Flat</title></head>\
        <body><p>Text of the report.</p><img src=\"figure.svg\" alt=\"\"></body></html>";
    const B: &str = "<!doctype html><html><head><meta charset=utf-8><title>B</title></head>\
        <body><p>Text of b.</p></body></html>";
    let app = mount().await;
    // A report and the figure it shows, picked side by side: it shows.
    pick_files(
        &app,
        &[
            ("flat.html", "text/html", FLAT),
            ("figure.svg", "image/svg+xml", SQUARE),
        ],
    );
    let width = |document: &Document| {
        document
            .query_selector("img")
            .ok()
            .flatten()
            .and_then(|img| js_sys::Reflect::get(&img, &JsValue::from_str("naturalWidth")).ok())
            .and_then(|width| width.as_f64())
    };
    until("the figure", || {
        app.frame()
            .is_some_and(|(_, document)| width(&document) == Some(40.0))
    })
    .await;
    // Two documents with annotations: it asks which, and they go into it.
    pick_files(
        &app,
        &[
            ("a.html", "text/html", DOCUMENT),
            ("b.html", "text/html", B),
            (
                "notes.jsonld",
                "application/ld+json",
                &annotation_on("Text of b."),
            ),
        ],
    );
    until("the question", || app.has(".chooser")).await;
    app.press(".chooser", "b.html");
    until("b, with its annotation", || {
        app.text(".bar .document") == "b.html" && app.count(".sidebar .entry") == 1
    })
    .await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn files_dropped_on_the_app_or_the_document_come_in() {
    let app = mount().await;
    // On the app, with nothing open yet.
    assert!(drop_on(
        &app.find("main"),
        &files_of(&[("toy.html", "text/html", DOCUMENT)])
    ));
    until("the document", || app.frame().is_some()).await;
    // On the document, whose drops the app's window never hears.
    let (_, document) = app.frame().unwrap();
    let notes = annotation_on("Let the alphabet be finite.");
    assert!(drop_on(
        &document,
        &files_of(&[("notes.jsonld", "application/ld+json", &notes)])
    ));
    until("the annotation", || app.count(".sidebar .entry") == 1).await;
    // Text is no files: it is left to whatever it is dropped on.
    let words = web_sys::DataTransfer::new().unwrap();
    words.set_data("text/plain", "Some words.").unwrap();
    assert!(!drop_on(&app.find("main"), &words));
    forget_everything();
}

#[wasm_bindgen_test]
async fn a_dropped_folder_is_read_whole_with_its_paths() {
    // A drop hands over the file system's entries, with callbacks, and a
    // folder's entries in batches until an empty one; these stand in.
    let folder = js_sys::Function::new_no_args(
        "const file = (path, text) => ({
            isDirectory: false, isFile: true, name: path.split('/').pop(), fullPath: path,
            file: (ok) => ok(new File([text], path.split('/').pop())),
        });
        const folder = (path, entries) => ({
            isDirectory: true, isFile: false, name: path.split('/').pop(), fullPath: path,
            createReader: () => {
                const batches = [entries.slice(0, 1), entries.slice(1), []];
                return { readEntries: (ok) => ok(batches.shift()) };
            },
        });
        return folder('/report', [
            file('/report/report.html', 'html'),
            folder('/report/report_files', [
                file('/report/report_files/style.css', 'css'),
                file('/report/report_files/figure.svg', 'svg'),
            ]),
        ]);",
    )
    .call0(&JsValue::NULL)
    .unwrap();
    let files = incoming::files_in(folder.unchecked_ref()).await;
    let mut paths: Vec<String> = files.into_iter().map(|(path, _)| path).collect();
    paths.sort();
    assert_eq!(
        paths,
        [
            "report.html",
            "report_files/figure.svg",
            "report_files/style.css"
        ]
    );
}

// ------------------------------------------------------------- the sidebar

/// How wide the sidebar and the frame beside it are drawn.
fn widths(app: &Mounted<impl Sized>) -> (f64, f64) {
    let width = |selector| app.find(selector).get_bounding_client_rect().width();
    (width(".sidebar"), width("iframe"))
}

/// Drag the sidebar's edge to `x` of the window, as a pointer does.
fn drag_edge(app: &Mounted<impl Sized>, x: f64) {
    let edge = app.find(".splitter");
    let at = edge.get_bounding_client_rect();
    let pointer = |name: &str, x: f64| {
        let init = web_sys::PointerEventInit::new();
        init.set_bubbles(true);
        init.set_pointer_id(1);
        init.set_client_x(x as i32);
        init.set_client_y((at.top() + 10.0) as i32);
        let event = web_sys::PointerEvent::new_with_event_init_dict(name, &init).unwrap();
        edge.dispatch_event(&event).unwrap();
    };
    pointer("pointerdown", at.left() + at.width() / 2.0);
    pointer("pointermove", x);
    pointer("pointerup", x);
}

#[wasm_bindgen_test]
async fn the_sidebar_is_hidden_and_shown_again() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(&app, &window, &document, "alphabet", "finite", "Here").await;
    let frame = widths(&app).1;

    app.find(".sidebar-toggle")
        .unchecked_into::<HtmlElement>()
        .click();
    until("the sidebar to go", || {
        app.find(".sidebar").has_attribute("hidden")
    })
    .await;
    assert!(app.find(".splitter").has_attribute("hidden"));
    // The document takes its room, and the button still says how many
    // annotations there are.
    until("a wider frame", || widths(&app).1 > frame + 200.0).await;
    assert_eq!(
        app.find(".sidebar-toggle")
            .get_attribute("aria-pressed")
            .as_deref(),
        Some("false")
    );
    assert_eq!(
        app.find(".sidebar-toggle")
            .get_attribute("title")
            .as_deref(),
        Some("Show the annotations (1)")
    );

    // Hidden it stays, on the next visit, until shown again.
    drop(app);
    let app = mount_again();
    app.open("toy.html", DOCUMENT).await;
    assert!(app.find(".sidebar").has_attribute("hidden"));
    app.find(".sidebar-toggle")
        .unchecked_into::<HtmlElement>()
        .click();
    until("the sidebar back", || {
        !app.find(".sidebar").has_attribute("hidden")
    })
    .await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn the_sidebar_is_as_wide_as_its_edge_is_dragged_within_limits() {
    let app = mount().await;
    app.open("toy.html", DOCUMENT).await;
    let main = app.find("main").get_bounding_client_rect();
    let near = |width: f64| (widths(&app).0 - width).abs() < 1.0;
    let said = || {
        app.find(".splitter")
            .get_attribute("aria-valuenow")
            .and_then(|value| value.parse::<f64>().ok())
            .unwrap_or_default()
    };
    let press = |key: &str| {
        let init = web_sys::KeyboardEventInit::new();
        init.set_bubbles(true);
        init.set_key(key);
        let event =
            web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
        app.find(".splitter").dispatch_event(&event).unwrap();
    };

    // Its edge follows the pointer, and the frame gives up the room: here
    // halfway from where it starts to the widest it may be, since the room
    // is the window's, and headless Chrome's is 780 pixels wide unless told
    // otherwise.
    let widest = main.width() - 320.0;
    let (start, frame) = widths(&app);
    let wider = ((start + widest) / 2.0).round();
    drag_edge(&app, main.right() - wider);
    until("a wider sidebar", || near(wider)).await;
    assert!(widths(&app).1 < frame);
    // No narrower than 240 pixels, however far to the right, and that is
    // where the next step starts from: one step left is one step wider.
    drag_edge(&app, main.right() - 100.0);
    until("the narrowest", || near(240.0)).await;
    assert_eq!(said(), 240.0);
    press("ArrowLeft");
    until("a step wider", || near(256.0)).await;
    // No wider than leaves the document 320, however far to the left.
    drag_edge(&app, main.left() + 100.0);
    until("the widest", || near(widest)).await;
    assert!((said() - widest).abs() < 1.0);
    press("ArrowRight");
    until("a step narrower", || near(widest - 16.0)).await;

    // And the next visit finds it as it was left.
    drop(app);
    let app = mount_again();
    app.open("toy.html", DOCUMENT).await;
    assert!((widths(&app).0 - (widest - 16.0)).abs() < 1.0);
    forget_everything();
}

// ----------------------------------------------------- phase 6: folders

/// Files as `<input webkitdirectory>` gives them, each knowing its path in
/// the folder, the folder's own name first. A constructed File has no path,
/// so one is defined on it, as the getter would give it.
fn pick_folder(app: &Mounted<impl Sized>, folder: &str, files: &[(&str, &str, &str)]) {
    let transfer = web_sys::DataTransfer::new().unwrap();
    for (path, kind, content) in files {
        let bytes = js_sys::Uint8Array::from(content.as_bytes());
        let options = web_sys::FilePropertyBag::new();
        options.set_type(kind);
        let name = path.rsplit('/').next().unwrap();
        let file = web_sys::File::new_with_u8_array_sequence_and_options(
            &js_sys::Array::of1(&bytes),
            name,
            &options,
        )
        .unwrap();
        let descriptor = js_sys::Object::new();
        let path = JsValue::from_str(&format!("{folder}/{path}"));
        js_sys::Reflect::set(&descriptor, &JsValue::from_str("value"), &path).unwrap();
        js_sys::Object::define_property(
            &file,
            &JsValue::from_str("webkitRelativePath"),
            &descriptor,
        );
        transfer.items().add_with_file(&file).unwrap();
    }
    let input: web_sys::HtmlInputElement = app.find("input[name=folder]").unchecked_into();
    input.set_files(transfer.files().as_ref());
    input.dispatch_event(&event("change")).unwrap();
}

fn computed(window: &Window, element: &Element, property: &str) -> String {
    window
        .get_computed_style(element)
        .unwrap()
        .unwrap()
        .get_property_value(property)
        .unwrap()
}

/// A Quarto report as it is rendered without `embed-resources`.
const REPORT: &str = "<!doctype html><html><head><meta charset=utf-8><title>Report</title>\
    <link rel=stylesheet href=\"report_files/style.css\"></head>\
    <body><p>Text of the report.</p><img src=\"./report_files/figure.svg\" alt=\"\"></body></html>";
const SQUARE: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"30\"></svg>";

#[wasm_bindgen_test]
async fn a_folder_opens_its_document_with_the_files_beside_it() {
    capture_downloads();
    let app = mount().await;
    pick_folder(
        &app,
        "report",
        &[
            ("report.html", "text/html", REPORT),
            (
                "report_files/style.css",
                "text/css",
                "p { color: rgb(1, 2, 3); background-image: url(\"dot.svg\") }",
            ),
            ("report_files/figure.svg", "image/svg+xml", SQUARE),
            ("report_files/dot.svg", "image/svg+xml", SQUARE),
            // A library's page, further down: not a document to choose.
            (
                "report_files/libs/widget.html",
                "text/html",
                "<p>widget</p>",
            ),
        ],
    );
    until("the frame", || app.frame().is_some()).await;
    let (window, document) = app.frame().unwrap();
    assert!(!app.has(".chooser"));
    assert_eq!(app.text(".bar .document"), "report.html");

    // Its stylesheet applies, with the stylesheet's own reference rewritten.
    let paragraph = document.query_selector("p").unwrap().unwrap();
    until("the stylesheet", || {
        computed(&window, &paragraph, "color") == "rgb(1, 2, 3)"
    })
    .await;
    assert!(computed(&window, &paragraph, "background-image").contains("blob:"));
    // Its figure loads.
    let figure = document.query_selector("img").unwrap().unwrap();
    let width = || {
        js_sys::Reflect::get(&figure, &JsValue::from_str("naturalWidth"))
            .unwrap()
            .as_f64()
    };
    until("the figure", || width() == Some(40.0)).await;

    // It is annotated as itself: what is saved is what was read, with no
    // trace of the URLs the frame was given.
    select_text(&window, &document, "Text", "report");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Highlight");
    until("the entry", || app.count(".sidebar .entry") == 1).await;
    app.press(".export", "HTML with annotations (.html)");
    let (_, saved) = last_download().expect("a download");
    let block = saved.find("<script type=\"application/ld+json\"").unwrap();
    assert_eq!(saved[..block], REPORT[..REPORT.find("</body>").unwrap()]);
    assert!(!saved.contains("blob:"));
}

#[wasm_bindgen_test]
async fn a_folder_of_several_documents_asks_which() {
    let app = mount().await;
    pick_folder(
        &app,
        "site",
        &[
            (
                "index.html",
                "text/html",
                "<!doctype html><p>Home page.</p>",
            ),
            ("about.html", "text/html", "<!doctype html><p>About us.</p>"),
            (
                "posts/one.html",
                "text/html",
                "<!doctype html><p>A post.</p>",
            ),
        ],
    );
    until("the choice", || app.has(".chooser")).await;
    let offered = app.root.query_selector_all(".chooser li button").unwrap();
    let offered: Vec<String> = (0..offered.length())
        .filter_map(|i| offered.get(i)?.text_content())
        .collect();
    assert_eq!(offered, ["about.html", "index.html"]);

    app.press(".chooser", "index.html");
    until("the frame", || app.frame().is_some()).await;
    let (_, document) = app.frame().unwrap();
    assert_eq!(
        document.body().unwrap().text_content().unwrap(),
        "Home page."
    );
    assert!(!app.has(".chooser"));
}

// ---------------------------------------------------------- undo and redo

/// The bar's Undo or Redo.
fn history_button(app: &Mounted<impl Sized>, label: &str) -> Element {
    app.find(&format!(".bar .history > button[aria-label={label}]"))
}

fn click(element: Element) {
    element.unchecked_into::<HtmlElement>().click();
}

/// Whether `element` is off.
fn off(element: Element) -> bool {
    element.has_attribute("disabled")
}

/// Ctrl and `key` pressed on `target`, with Shift if `shift`.
fn chord(target: &web_sys::EventTarget, key: &str, shift: bool) {
    let init = web_sys::KeyboardEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_key(key);
    init.set_ctrl_key(true);
    init.set_shift_key(shift);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    target.dispatch_event(&event).unwrap();
}

/// The comments in the sidebar, in order.
fn comments(app: &Mounted<impl Sized>) -> Vec<String> {
    let found = app
        .root
        .query_selector_all(".sidebar .entry .comment")
        .unwrap();
    (0..found.length())
        .filter_map(|i| found.get(i)?.text_content())
        .collect()
}

/// Wait for the tip of `button` to read `tip`.
async fn tip_is(app: &Mounted<impl Sized>, button: &str, tip: &str) {
    until(tip, || {
        history_button(app, button)
            .get_attribute("title")
            .as_deref()
            == Some(tip)
    })
    .await;
}

#[wasm_bindgen_test]
async fn undo_and_redo_walk_back_and_forth_through_changes() {
    let app = mount().await;
    // Between + and the download icon, two arrows that turn, off while
    // there is nothing to undo or redo.
    let controls = app
        .root
        .query_selector_all(
            ".bar details.add > summary, .bar .history > button, .bar details.export > summary",
        )
        .unwrap();
    let labels: Vec<String> = (0..controls.length())
        .filter_map(|i| {
            controls
                .get(i)?
                .unchecked_into::<Element>()
                .get_attribute("aria-label")
        })
        .collect();
    assert_eq!(labels, ["Open", "Undo", "Redo", "Export"]);
    for label in ["Undo", "Redo"] {
        let button = history_button(&app, label);
        assert!(button.query_selector("svg.icon").unwrap().is_some());
        assert!(off(button), "{label} with nothing to do");
    }

    let (window, document) = app.open("toy.html", DOCUMENT).await;
    assert!(off(history_button(&app, "Undo")));
    // A comment, a change to it, and its deletion: three steps.
    comment_on(&app, &window, &document, "alphabet", "finite", "First").await;
    tip_is(&app, "Undo", "Undo the new comment (Ctrl+Z)").await;
    app.press(".sidebar .entry", "Edit");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    app.type_comment("Second");
    app.press(".overlay.editor", "Save");
    until("the change", || comments(&app) == ["Second"]).await;
    tip_is(&app, "Undo", "Undo the change to a comment (Ctrl+Z)").await;
    app.press(".sidebar .entry", "Delete");
    until("the question", || {
        app.text(".sidebar .entry").contains("Confirm delete")
    })
    .await;
    app.press(".sidebar .entry", "Confirm delete");
    until("the deletion", || app.count(".sidebar .entry") == 0).await;
    tip_is(&app, "Undo", "Undo the deletion (Ctrl+Z)").await;
    assert!(off(history_button(&app, "Redo")));

    // Back, a step at a time.
    click(history_button(&app, "Undo"));
    until("the comment back", || comments(&app) == ["Second"]).await;
    click(history_button(&app, "Undo"));
    until("its first wording", || comments(&app) == ["First"]).await;
    click(history_button(&app, "Undo"));
    until("no comment", || app.count(".sidebar .entry") == 0).await;
    until("nothing to undo", || off(history_button(&app, "Undo"))).await;
    tip_is(&app, "Redo", "Redo the new comment (Ctrl+Shift+Z)").await;
    // And forth.
    click(history_button(&app, "Redo"));
    until("the comment again", || comments(&app) == ["First"]).await;
    click(history_button(&app, "Redo"));
    until("its change again", || comments(&app) == ["Second"]).await;
    tip_is(&app, "Redo", "Redo the deletion (Ctrl+Shift+Z)").await;

    // A new change leaves nothing to redo.
    select_text(&window, &document, "the value converges", "O(1");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Highlight");
    until("the highlight", || app.count(".sidebar .entry") == 2).await;
    tip_is(&app, "Undo", "Undo the new highlight (Ctrl+Z)").await;
    until("nothing to redo", || off(history_button(&app, "Redo"))).await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn undo_and_redo_answer_their_keys_except_in_text_fields() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(&app, &window, &document, "alphabet", "finite", "Kept").await;
    let outside: web_sys::EventTarget = host().body().unwrap().into();
    let inside: web_sys::EventTarget = document.body().unwrap().into();
    // Ctrl+Z in the app, then Ctrl+Shift+Z in the document, and back.
    chord(&outside, "z", false);
    until("undone", || app.count(".sidebar .entry") == 0).await;
    chord(&inside, "Z", true);
    until("redone", || app.count(".sidebar .entry") == 1).await;
    chord(&inside, "z", false);
    until("undone in the document", || {
        app.count(".sidebar .entry") == 0
    })
    .await;
    // Ctrl+Y redoes too.
    chord(&outside, "y", false);
    until("redone by Ctrl+Y", || app.count(".sidebar .entry") == 1).await;

    // In a field with text, the keys are the field's.
    chord(&app.find("input[name=name]"), "z", false);
    app.press(".sidebar .entry", "Edit");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    chord(&app.find(".overlay.editor textarea"), "z", false);
    sleep(Duration::from_millis(100)).await;
    assert_eq!(comments(&app), ["Kept"]);
    forget_everything();
}

#[wasm_bindgen_test]
async fn an_import_is_undone_whole() {
    let app = mount().await;
    app.open("toy.html", DOCUMENT).await;
    let notes = format!(
        "[{}, {}]",
        annotation_on("alphabet"),
        annotation_on("converges").replace("urn:uuid:sent", "urn:uuid:sent-too")
    );
    import(&app, "notes.jsonld", &notes);
    until("both", || app.count(".sidebar .entry") == 2).await;
    tip_is(&app, "Undo", "Undo the import of notes.jsonld (Ctrl+Z)").await;
    // A comment saved as it was is left as it was, its date included: it
    // came without one, and gets none. No step of its own.
    app.press(".sidebar .entry", "Edit");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    app.press(".overlay.editor", "Save");
    until("the editor closed", || !app.has(".overlay.editor")).await;
    tip_is(&app, "Undo", "Undo the import of notes.jsonld (Ctrl+Z)").await;
    click(history_button(&app, "Undo"));
    until("neither", || app.count(".sidebar .entry") == 0).await;
    click(history_button(&app, "Redo"));
    until("both again", || app.count(".sidebar .entry") == 2).await;
    // Imported again, nothing changes, and there is no step to undo: the
    // undo after it undoes the first import.
    import(&app, "notes.jsonld", &notes);
    until("the notice", || {
        app.text(".notice").contains("2 already here")
    })
    .await;
    click(history_button(&app, "Undo"));
    until("neither again", || app.count(".sidebar .entry") == 0).await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn a_document_opened_starts_a_history_of_its_own() {
    {
        let app = mount().await;
        let (window, document) = app.open("toy.html", DOCUMENT).await;
        comment_on(&app, &window, &document, "alphabet", "finite", "Kept").await;
        comment_on(&app, &window, &document, "the value", "O(1", "Undone").await;
        click(history_button(&app, "Undo"));
        until("one left", || comments(&app) == ["Kept"]).await;
        // Another document has nothing to undo or redo.
        app.open("other.html", "<!doctype html><p>Something else.</p>")
            .await;
        until("a fresh history", || {
            off(history_button(&app, "Undo")) && off(history_button(&app, "Redo"))
        })
        .await;
    }
    // What this browser kept is what the undo left, and the history of the
    // document opened again begins with it.
    let app = mount_again();
    app.open("toy.html", DOCUMENT).await;
    until("the kept comment", || comments(&app) == ["Kept"]).await;
    assert!(off(history_button(&app, "Undo")));
    assert!(off(history_button(&app, "Redo")));
    forget_everything();
}

#[wasm_bindgen_test]
async fn undoing_an_annotation_closes_what_showed_it() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    let outside: web_sys::EventTarget = host().body().unwrap().into();
    comment_on(&app, &window, &document, "alphabet", "finite", "Here").await;
    // Its popover closes.
    let (x, y) = centre_of(&document, "alphabet");
    release(&document, x, y);
    until("the popover", || app.has(".overlay.popover")).await;
    chord(&outside, "z", false);
    until("the popover closed", || !app.has(".overlay.popover")).await;
    // Its editor closes, and hands back the comment being written.
    chord(&outside, "Z", true);
    until("the annotation back", || app.count(".sidebar .entry") == 1).await;
    app.press(".sidebar .entry", "Edit");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    app.type_comment("Half written");
    chord(&outside, "z", false);
    until("the editor closed", || !app.has(".overlay.editor")).await;
    assert!(
        app.text(".notice")
            .contains("Your comment was: Half written")
    );
    forget_everything();
}

#[wasm_bindgen_test]
async fn an_undone_deletion_puts_the_annotation_back_in_its_place() {
    let app = mount().await;
    app.open("toy.html", DOCUMENT).await;
    // Three that the document does not hold, listed as they came.
    let notes: Vec<String> = ["one", "two", "three"]
        .iter()
        .map(|n| {
            annotation_on(&format!("Nowhere {n}"))
                .replace("urn:uuid:sent", &format!("urn:uuid:{n}"))
        })
        .collect();
    import(&app, "notes.jsonld", &format!("[{}]", notes.join(", ")));
    let quotes = || {
        let found = app
            .root
            .query_selector_all(".sidebar .entry.unanchored blockquote")
            .unwrap();
        (0..found.length())
            .filter_map(|i| found.get(i)?.text_content())
            .collect::<Vec<_>>()
    };
    until("the three", || quotes().len() == 3).await;
    let order = quotes();
    app.press(".sidebar .entry[data-id='urn:uuid:two']", "Delete");
    until("the question", || {
        app.text(".sidebar .entry[data-id='urn:uuid:two']")
            .contains("Confirm delete")
    })
    .await;
    app.press(".sidebar .entry[data-id='urn:uuid:two']", "Confirm delete");
    until("two left", || quotes().len() == 2).await;
    click(history_button(&app, "Undo"));
    until("three again", || quotes().len() == 3).await;
    assert_eq!(quotes(), order);
    forget_everything();
}

// ---------------------------------------------------------------- colours

/// Whether the swatch `label` under who you are is the one pressed.
fn pressed(app: &Mounted<impl Sized>, label: &str) -> bool {
    pressed_in(app, "details.identity", label)
}

/// Whether the swatch `label` within `within` is the one pressed.
fn pressed_in(app: &Mounted<impl Sized>, within: &str, label: &str) -> bool {
    app.find(&format!("{within} .swatch[aria-label={label}]"))
        .get_attribute("aria-pressed")
        .as_deref()
        == Some("true")
}

/// Open the editor of the one annotation in the sidebar.
async fn edit_the_entry(app: &Mounted<impl Sized>) {
    app.press(".sidebar .entry", "Edit");
    until("the editor", || app.has(".overlay.editor textarea")).await;
}

/// Pick `colour` in the open editor.
fn pick_in_editor(app: &Mounted<impl Sized>, colour: &str) {
    app.find(&format!(".overlay.editor .swatch[aria-label={colour}]"))
        .unchecked_into::<HtmlElement>()
        .click();
}

/// Choose `colour` under who you are.
async fn choose(app: &Mounted<impl Sized>, colour: &str) {
    app.find(&format!("details.identity .swatch[aria-label={colour}]"))
        .unchecked_into::<HtmlElement>()
        .click();
    until("the colour chosen", || pressed(app, colour)).await;
}

/// Move the hue slider under who you are to `hue`.
fn slide(app: &Mounted<impl Sized>, hue: u16) {
    let slider: web_sys::HtmlInputElement = app.find("details.identity input.hue").unchecked_into();
    slider.set_value(&hue.to_string());
    slider.dispatch_event(&event("input")).unwrap();
}

/// Highlight `from`..`to` through the menu.
async fn highlight_text(
    app: &Mounted<impl Sized>,
    window: &Window,
    document: &Document,
    from: &str,
    to: &str,
) {
    let before = app.count(".sidebar .entry");
    select_text(window, document, from, to);
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Highlight");
    until("the highlight", || {
        app.count(".sidebar .entry") == before + 1
    })
    .await;
}

#[wasm_bindgen_test]
async fn your_colour_is_chosen_under_who_you_are() {
    capture_downloads();
    {
        let app = mount().await;
        // Between your name and your identifier: four named colours and a
        // slider for any hue, yellow at first.
        let fields = app
            .root
            .query_selector_all(
                "details.identity .panel :is(input[name=name], .colours, input[name=iri])",
            )
            .unwrap();
        let order: Vec<String> = (0..fields.length())
            .filter_map(|i| {
                let field = fields.get(i)?.unchecked_into::<Element>();
                field
                    .get_attribute("name")
                    .or_else(|| Some(field.class_name()))
            })
            .collect();
        assert_eq!(order, ["name", "colours", "iri"]);
        let swatches = app
            .root
            .query_selector_all("details.identity .swatch")
            .unwrap();
        let names: Vec<String> = (0..swatches.length())
            .filter_map(|i| {
                swatches
                    .get(i)?
                    .unchecked_into::<Element>()
                    .get_attribute("aria-label")
            })
            .collect();
        assert_eq!(names, ["Yellow", "Aqua", "Blue", "Pink"]);
        assert!(app.has("details.identity input.hue[type=range]"));
        assert!(pressed(&app, "Yellow"));

        // A sentence in aqua, then a word inside it in pink: the word shows
        // pink, darker for the overlap, and the sentence stays aqua around
        // it, as it was made.
        let (window, document) = app.open("toy.html", DOCUMENT).await;
        choose(&app, "Aqua").await;
        highlight_text(&app, &window, &document, "Let the", "finite").await;
        until("aqua", || painted(&window, "html-annotator-hue184") == 1).await;
        choose(&app, "Pink").await;
        highlight_text(&app, &window, &document, "alphabet", "alphabet").await;
        until("the overlap", || {
            painted(&window, "html-annotator-hue4-2") == 1
                && painted(&window, "html-annotator-hue184") == 2
        })
        .await;
        assert_eq!(painted(&window, "html-annotator"), 0);
        // Neither popup offers colours: the menu after a selection, and the
        // popover of an annotation.
        select_text(&window, &document, "the value", "converges");
        until("the menu", || app.has(".overlay.menu")).await;
        assert!(!app.has(".overlay.menu .colours"));
        window
            .get_selection()
            .unwrap()
            .unwrap()
            .remove_all_ranges()
            .unwrap();
        let (x, y) = centre_of(&document, "alphabet");
        release(&document, x, y);
        until("the popover", || app.has(".overlay.popover")).await;
        assert!(!app.has(".overlay.popover .colours"));
        // The sidebar marks each quote in its colour.
        let marks: Vec<String> = ["Let the", "alphabet"]
            .iter()
            .map(|quote| {
                let entries = app.root.query_selector_all(".sidebar .entry").unwrap();
                (0..entries.length())
                    .filter_map(|i| entries.get(i))
                    .map(|entry| entry.unchecked_into::<Element>())
                    .find(|entry| {
                        entry
                            .query_selector("blockquote")
                            .unwrap()
                            .and_then(|q| q.text_content())
                            .is_some_and(|text| text.starts_with(quote))
                    })
                    .and_then(|entry| entry.get_attribute("style"))
                    .unwrap_or_default()
            })
            .collect();
        assert!(
            marks[0].contains(&Colour::AQUA.shades()[0].css()),
            "{marks:?}"
        );
        assert!(
            marks[1].contains(&Colour::PINK.shades()[0].css()),
            "{marks:?}"
        );

        // Exported as the REC's styles: a stylesheet of the annotation's own,
        // and a class on its target.
        app.press(".export", "W3C annotations (.jsonld)");
        let (_, exported) = last_download().expect("a download");
        let exported: serde_json::Value = serde_json::from_str(&exported).unwrap();
        let items = exported["first"]["items"].as_array().unwrap();
        let classes: Vec<&str> = items
            .iter()
            .filter_map(|item| item["target"]["styleClass"].as_str())
            .collect();
        assert_eq!(classes, ["aqua", "pink"]);
        for item in items {
            assert_eq!(item["stylesheet"]["type"], "CssStylesheet");
        }
    }
    // Kept in this browser, as your name is: the next visit is in pink.
    let app = mount_again();
    assert!(pressed(&app, "Pink"));
    forget_everything();
}

#[wasm_bindgen_test]
async fn any_hue_is_chosen_with_the_slider() {
    capture_downloads();
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    slide(&app, 217);
    until("no named colour", || {
        ["Yellow", "Aqua", "Blue", "Pink"]
            .iter()
            .all(|name| !pressed(&app, name))
    })
    .await;
    highlight_text(&app, &window, &document, "alphabet", "finite").await;
    until("its hue", || painted(&window, "html-annotator-hue217") == 1).await;
    app.press(".export", "W3C annotations (.jsonld)");
    let (_, exported) = last_download().expect("a download");
    let exported: serde_json::Value = serde_json::from_str(&exported).unwrap();
    assert_eq!(
        exported["first"]["items"][0]["target"]["styleClass"],
        "hue-217"
    );
    forget_everything();
}

#[wasm_bindgen_test]
async fn colours_come_back_with_an_import() {
    capture_downloads();
    let exported = {
        let app = mount().await;
        let (window, document) = app.open("toy.html", DOCUMENT).await;
        choose(&app, "Blue").await;
        highlight_text(&app, &window, &document, "alphabet", "finite").await;
        app.press(".export", "W3C annotations (.jsonld)");
        last_download().expect("a download").1
    };
    forget_everything();
    let app = mount().await;
    let (window, _) = app.open("toy.html", DOCUMENT).await;
    import(&app, "toy.annotations.jsonld", &exported);
    until("the import", || app.count(".sidebar .entry") == 1).await;
    until("blue", || painted(&window, "html-annotator-hue274") == 1).await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn an_annotation_s_colour_is_changed_in_its_edit_window() {
    capture_downloads();
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    // A new comment is in its maker's colour: its editor offers none.
    select_text(&window, &document, "alphabet", "finite");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Comment");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    assert!(!app.has(".overlay.editor .colours"));
    app.type_comment("First");
    app.press(".overlay.editor", "Save");
    until("the comment", || app.count(".sidebar .entry") == 1).await;
    until("yellow", || painted(&window, "html-annotator") == 1).await;

    // Editing it, its colour, yellow; what is picked waits for *Save*, and
    // *Cancel* forgets it.
    edit_the_entry(&app).await;
    assert!(pressed_in(&app, ".overlay.editor", "Yellow"));
    pick_in_editor(&app, "Pink");
    until("pink picked", || {
        pressed_in(&app, ".overlay.editor", "Pink")
    })
    .await;
    sleep(Duration::from_millis(100)).await;
    assert_eq!(painted(&window, "html-annotator"), 1);
    app.press(".overlay.editor", "Cancel");
    until("the editor closed", || !app.has(".overlay.editor")).await;
    edit_the_entry(&app).await;
    assert!(pressed_in(&app, ".overlay.editor", "Yellow"));

    // Saved, the colour alone is a change, and one step to undo.
    pick_in_editor(&app, "Pink");
    app.press(".overlay.editor", "Save");
    until("pink", || painted(&window, "html-annotator-hue4") == 1).await;
    assert_eq!(painted(&window, "html-annotator"), 0);
    tip_is(&app, "Undo", "Undo the change of colour (Ctrl+Z)").await;
    app.press(".export", "W3C annotations (.jsonld)");
    let (_, exported) = last_download().expect("a download");
    let exported: serde_json::Value = serde_json::from_str(&exported).unwrap();
    assert_eq!(
        exported["first"]["items"][0]["target"]["styleClass"],
        "pink"
    );

    // The text and the colour together are one step too.
    edit_the_entry(&app).await;
    assert!(pressed_in(&app, ".overlay.editor", "Pink"));
    app.type_comment("Second");
    pick_in_editor(&app, "Aqua");
    app.press(".overlay.editor", "Save");
    until("aqua", || painted(&window, "html-annotator-hue184") == 1).await;
    assert_eq!(comments(&app), ["Second"]);
    tip_is(
        &app,
        "Undo",
        "Undo the change to a comment and its colour (Ctrl+Z)",
    )
    .await;
    click(history_button(&app, "Undo"));
    until("pink again", || {
        painted(&window, "html-annotator-hue4") == 1
    })
    .await;
    assert_eq!(comments(&app), ["First"]);

    // Any hue, with the editor's slider.
    edit_the_entry(&app).await;
    let slider: web_sys::HtmlInputElement = app.find(".overlay.editor input.hue").unchecked_into();
    slider.set_value("217");
    slider.dispatch_event(&event("input")).unwrap();
    app.press(".overlay.editor", "Save");
    until("its hue", || painted(&window, "html-annotator-hue217") == 1).await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn a_highlight_s_colour_is_changed_in_its_edit_window_too() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    highlight_text(&app, &window, &document, "alphabet", "finite").await;
    edit_the_entry(&app).await;
    pick_in_editor(&app, "Blue");
    app.press(".overlay.editor", "Save");
    until("blue", || painted(&window, "html-annotator-hue274") == 1).await;
    // Still a highlight: saved with no text.
    assert_eq!(app.text(".sidebar .entry .comment"), "Highlight");
    forget_everything();
}

// ------------------------------------------------------- keyboard and touch

/// `key` pressed on `target`, as a keydown.
fn key(target: &web_sys::EventTarget, key: &str) {
    let init = web_sys::KeyboardEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_key(key);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    target.dispatch_event(&event).unwrap();
}

/// The sidebar's entries, in order.
fn entries(app: &Mounted<impl Sized>) -> Vec<HtmlElement> {
    let found = app.root.query_selector_all(".sidebar .entry").unwrap();
    (0..found.length())
        .filter_map(|i| found.get(i))
        .map(|node| node.unchecked_into())
        .collect()
}

/// The `data-id` of the element that has the focus, if it is an entry.
fn focused_entry() -> Option<String> {
    host().active_element()?.get_attribute("data-id")
}

fn tab_stops(app: &Mounted<impl Sized>) -> Vec<String> {
    entries(app)
        .iter()
        .map(|entry| entry.get_attribute("tabindex").unwrap_or_default())
        .collect()
}

/// Three annotations in reading order: two comments and a highlight.
async fn three(app: &Mounted<impl Sized>, window: &Window, document: &Document) -> Vec<String> {
    comment_on(app, window, document, "alphabet", "finite", "One").await;
    comment_on(app, window, document, "the value converges", "O(1", "Two").await;
    highlight_text(app, window, document, "This", "follows").await;
    entries(app)
        .iter()
        .map(|entry| entry.get_attribute("data-id").unwrap())
        .collect()
}

#[wasm_bindgen_test]
async fn the_sidebar_is_a_list_to_move_through() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    let ids = three(&app, &window, &document).await;
    // One stop for Tab: the first entry, until another is current.
    assert_eq!(tab_stops(&app), ["0", "-1", "-1"]);
    entries(&app)[0].focus().unwrap();
    until("the first current", || {
        entries(&app)[0].get_attribute("aria-current").as_deref() == Some("true")
    })
    .await;
    // Brought into view, in focus.
    until("in focus", || painted(&window, "html-annotator-focus") == 1).await;
    // The arrows, Home and End move through it.
    key(&entries(&app)[0], "ArrowDown");
    until("the second", || focused_entry().as_ref() == Some(&ids[1])).await;
    until("the second the stop", || {
        tab_stops(&app) == ["-1", "0", "-1"]
    })
    .await;
    key(&entries(&app)[1], "End");
    until("the last", || focused_entry().as_ref() == Some(&ids[2])).await;
    key(&entries(&app)[2], "ArrowDown");
    sleep(Duration::from_millis(50)).await;
    assert_eq!(focused_entry().as_ref(), Some(&ids[2]), "past the end");
    key(&entries(&app)[2], "Home");
    until("the first", || focused_entry().as_ref() == Some(&ids[0])).await;
    key(&entries(&app)[0], "ArrowUp");
    until("the first still", || {
        focused_entry().as_ref() == Some(&ids[0])
    })
    .await;

    // Enter edits it, and closing the editor gives the focus back.
    key(&entries(&app)[0], "Enter");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    app.press(".overlay.editor", "Cancel");
    until("the focus back", || {
        !app.has(".overlay.editor") && focused_entry().as_ref() == Some(&ids[0])
    })
    .await;

    // Delete asks once more, then deletes, and the next takes the focus.
    key(&entries(&app)[0], "Delete");
    until("the question", || {
        app.text(".sidebar .entry").contains("Confirm delete")
    })
    .await;
    key(&entries(&app)[0], "Delete");
    until("the deletion", || app.count(".sidebar .entry") == 2).await;
    until("the next in focus", || {
        focused_entry().as_ref() == Some(&ids[1])
    })
    .await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn j_and_k_move_through_the_annotations_from_anywhere() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    let ids = three(&app, &window, &document).await;
    let in_document: web_sys::EventTarget = document.body().unwrap().into();
    let in_app: web_sys::EventTarget = host().body().unwrap().into();
    key(&in_document, "j");
    until("the first", || focused_entry().as_ref() == Some(&ids[0])).await;
    key(&in_app, "j");
    until("the second", || focused_entry().as_ref() == Some(&ids[1])).await;
    key(&in_document, "k");
    until("the first again", || {
        focused_entry().as_ref() == Some(&ids[0])
    })
    .await;
    // Not while typing.
    key(&app.find("input[name=name]"), "j");
    sleep(Duration::from_millis(50)).await;
    assert_eq!(focused_entry().as_ref(), Some(&ids[0]));

    // With the sidebar hidden, the next one's popover opens, and takes the
    // focus; Escape closes it.
    app.find(".sidebar-toggle")
        .unchecked_into::<HtmlElement>()
        .click();
    until("the sidebar hidden", || {
        app.find(".sidebar").has_attribute("hidden")
    })
    .await;
    key(&in_app, "j");
    until("its popover", || {
        app.has(".overlay.popover") && app.text(".overlay.popover .comment") == "Two"
    })
    .await;
    until("the focus in it", || {
        host()
            .active_element()
            .is_some_and(|element| element.closest(".overlay.popover").ok().flatten().is_some())
    })
    .await;
    key(&host().active_element().unwrap(), "Escape");
    until("closed", || !app.has(".overlay.popover")).await;
    app.find(".sidebar-toggle")
        .unchecked_into::<HtmlElement>()
        .click();
    forget_everything();
}

#[wasm_bindgen_test]
async fn text_selected_by_keys_is_commented_with_c_and_highlighted_with_h() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    let in_document: web_sys::EventTarget = document.body().unwrap().into();
    let keyup = |document: &Document| {
        let init = web_sys::KeyboardEventInit::new();
        init.set_bubbles(true);
        init.set_key("ArrowRight");
        init.set_shift_key(true);
        let event =
            web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keyup", &init).unwrap();
        document.dispatch_event(&event).unwrap();
    };
    // Shift and the arrows, as with caret browsing: the menu shows.
    select_range(&window, &document, "alphabet", "finite");
    keyup(&document);
    until("the menu", || app.has(".overlay.menu")).await;
    key(&in_document, "h");
    until("the highlight", || app.count(".sidebar .entry") == 1).await;
    assert!(!app.has(".overlay.menu"));
    assert_eq!(app.text(".sidebar .entry .comment"), "Highlight");
    select_range(&window, &document, "the value", "converges");
    keyup(&document);
    until("the menu", || app.has(".overlay.menu")).await;
    key(&in_document, "c");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    assert!(
        app.text(".overlay.editor blockquote")
            .contains("the value converges")
    );
    forget_everything();
}

#[wasm_bindgen_test]
async fn a_selection_that_rests_is_offered_the_menu() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    // As touch handles move a selection: no pointer lifted, no key
    // released.
    select_range(&window, &document, "alphabet", "finite");
    until("the menu", || app.has(".overlay.menu")).await;
    // Gone, the menu goes with it.
    window
        .get_selection()
        .unwrap()
        .unwrap()
        .remove_all_ranges()
        .unwrap();
    until("no menu", || !app.has(".overlay.menu")).await;
    // A pointer still down is still selecting: lifting it decides.
    let init = web_sys::PointerEventInit::new();
    init.set_bubbles(true);
    init.set_pointer_id(1);
    let down = web_sys::PointerEvent::new_with_event_init_dict("pointerdown", &init).unwrap();
    document.dispatch_event(&down).unwrap();
    select_range(&window, &document, "the value", "converges");
    sleep(Duration::from_millis(800)).await;
    assert!(!app.has(".overlay.menu"));
    release(&document, 0.0, 0.0);
    until("the menu on release", || app.has(".overlay.menu")).await;
    forget_everything();
}

/// The rules the app's stylesheet gives `selector` under media rules
/// whose condition holds `condition`: property and value.
fn rule_under(condition: &str, selector: &str, property: &str) -> Option<String> {
    let get = |object: &JsValue, key: &str| js_sys::Reflect::get(object, &JsValue::from_str(key));
    let sheets = js_sys::Array::from(&get(&host().into(), "styleSheets").ok()?);
    for sheet in sheets.iter() {
        let Ok(rules) = get(&sheet, "cssRules") else {
            continue;
        };
        for rule in js_sys::Array::from(&rules).iter() {
            let media = get(&rule, "conditionText")
                .ok()?
                .as_string()
                .unwrap_or_default();
            if !media.contains(condition) {
                continue;
            }
            for inner in js_sys::Array::from(&get(&rule, "cssRules").ok()?).iter() {
                let selectors = get(&inner, "selectorText")
                    .ok()?
                    .as_string()
                    .unwrap_or_default();
                if selectors.split(',').any(|s| s.trim() == selector) {
                    let style = get(&inner, "style").ok()?;
                    let get_value: js_sys::Function =
                        get(&style, "getPropertyValue").ok()?.unchecked_into();
                    return get_value
                        .call1(&style, &JsValue::from_str(property))
                        .ok()?
                        .as_string();
                }
            }
        }
    }
    None
}

#[wasm_bindgen_test]
async fn touch_needs_no_hover_and_has_targets_for_a_finger() {
    let _app = mount().await;
    // Without hover, an entry's Edit and Delete show.
    assert_eq!(
        rule_under("hover: none", ".entry .actions", "visibility").as_deref(),
        Some("visible")
    );
    // With a coarse pointer, controls are 44 pixels.
    for selector in [
        ".icon-button",
        "details.menu > summary.icon-button",
        ".overlay button",
        ".entry .actions button",
    ] {
        let size = rule_under("pointer: coarse", selector, "width")
            .filter(|width| !width.is_empty())
            .or_else(|| rule_under("pointer: coarse", selector, "min-width"));
        assert_eq!(size.as_deref(), Some("2.75rem"), "{selector}");
    }
}

// ---------------------------------------------------------------- the welcome

/// On a phone, or zoomed in, the welcome does not fit in the stage: it
/// scrolls, so that all of it can be read.
#[wasm_bindgen_test]
async fn the_welcome_scrolls_where_it_does_not_fit() {
    let app = mount().await;
    // The app on a small screen.
    let style = app.root.style();
    style.set_property("inset", "0 auto auto 0").unwrap();
    style.set_property("width", "360px").unwrap();
    style.set_property("height", "320px").unwrap();
    sleep(Duration::from_millis(50)).await;
    let last = app.find(".welcome > p:last-child");
    // The nearest box that cuts it off lets the reader scroll to it.
    let stage = app.find(".stage");
    let mut scroller = last.parent_element().unwrap();
    while scroller.scroll_height() <= scroller.client_height()
        && !scroller.is_same_node(Some(&stage))
    {
        scroller = scroller.parent_element().unwrap();
    }
    assert!(
        scroller.scroll_height() > scroller.client_height(),
        "the welcome fits after all"
    );
    let window = web_sys::window().unwrap();
    let overflow = computed(&window, &scroller, "overflow-y");
    assert!(
        matches!(overflow.as_str(), "auto" | "scroll"),
        "cut off by `overflow-y: {overflow}` on .{}, which a reader cannot scroll",
        scroller.class_name()
    );
    // Scrolled to the end, its last line shows.
    scroller.set_scroll_top(scroller.scroll_height());
    sleep(Duration::from_millis(20)).await;
    let (bottom, end) = (
        last.get_bounding_client_rect().bottom(),
        scroller.get_bounding_client_rect().bottom(),
    );
    assert!(
        bottom <= end + 1.0,
        "its end at {bottom}, the box's at {end}"
    );
}

// ------------------------------------------------------------ the menu

#[wasm_bindgen_test]
async fn the_menu_after_a_selection_is_two_icons_with_tips() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    select_text(&window, &document, "alphabet", "finite");
    until("the menu", || app.has(".overlay.menu")).await;
    // A speech bubble, then a highlighter: icons alone, each named, with a
    // tip that says which.
    let buttons = app.root.query_selector_all(".overlay.menu button").unwrap();
    let found: Vec<(String, String, bool, String)> = (0..buttons.length())
        .filter_map(|i| buttons.get(i))
        .map(|button| {
            let button: Element = button.unchecked_into();
            (
                button.get_attribute("aria-label").unwrap_or_default(),
                button.get_attribute("title").unwrap_or_default(),
                button.query_selector("svg.icon").unwrap().is_some(),
                button.text_content().unwrap_or_default().trim().to_string(),
            )
        })
        .collect();
    let expected = |name: &str| (name.to_string(), name.to_string(), true, String::new());
    assert_eq!(found, [expected("Comment"), expected("Highlight")]);
    // The bubble opens the editor; the highlighter makes a plain highlight.
    app.press(".overlay.menu", "Comment");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    app.press(".overlay.editor", "Cancel");
    select_text(&window, &document, "alphabet", "finite");
    until("the menu", || app.has(".overlay.menu")).await;
    app.press(".overlay.menu", "Highlight");
    until("the highlight", || app.count(".sidebar .entry") == 1).await;
    assert_eq!(app.text(".sidebar .entry .comment"), "Highlight");
    forget_everything();
}

// ------------------------------------------------- comments on an element

/// A report with a figure, its image laid out large enough to point at.
const FIGURES: &str = "<!doctype html><html><head><meta charset=utf-8><title>Figures</title></head>\
<body><h2>Results</h2><p>Text before.</p><figure id=\"fig-plot\">\
<img alt=\"A plot\" style=\"display:block;width:240px;height:120px;background:#ccc\">\
<figcaption>Figure 1: the plot</figcaption></figure><p>Text after.</p>\
<figure id=\"fig-chart\"><svg class=\"chart\" width=\"240\" height=\"120\">\
<rect width=\"240\" height=\"120\" fill=\"#eef\"/><path d=\"M0 100L240 20\" stroke=\"#33f\"/></svg>\
<figcaption>Figure 2: a drawing</figcaption></figure></body></html>";

/// The middle of the element `selector` selects in the frame.
fn middle_of(document: &Document, selector: &str) -> (f64, f64) {
    let rect = document
        .query_selector(selector)
        .unwrap()
        .unwrap()
        .get_bounding_client_rect();
    (
        (rect.left() + rect.right()) / 2.0,
        (rect.top() + rect.bottom()) / 2.0,
    )
}

/// A mouse event `kind` at `(x, y)` of the frame; whether nothing cancelled
/// it.
fn mouse(document: &Document, kind: &str, x: f64, y: f64) -> bool {
    let init = web_sys::MouseEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_client_x(x as i32);
    init.set_client_y(y as i32);
    let event = web_sys::MouseEvent::new_with_mouse_event_init_dict(kind, &init).unwrap();
    document.dispatch_event(&event).unwrap()
}

fn picking(app: &Mounted<impl Sized>, document: &Document) -> bool {
    app.find("button[aria-label='Comment on an element']")
        .get_attribute("aria-pressed")
        .as_deref()
        == Some("true")
        && document
            .document_element()
            .unwrap()
            .has_attribute("data-html-annotator-picking")
}

#[wasm_bindgen_test]
async fn an_element_is_picked_and_commented_on() {
    capture_downloads();
    let app = mount().await;
    let (window, document) = app.open("figures.html", FIGURES).await;
    click(app.find("button[aria-label='Comment on an element']"));
    until("picking", || picking(&app, &document)).await;
    // A drag selects no text meanwhile, in any browser: cancelling the press
    // is not enough in all of them.
    let user_select = |document: &Document| {
        document
            .default_view()
            .unwrap()
            .get_computed_style(&document.query_selector("figcaption").unwrap().unwrap())
            .unwrap()
            .unwrap()
            .get_property_value("user-select")
            .unwrap()
    };
    assert_eq!(user_select(&document), "none");
    // The element under the pointer is outlined, and named beside it.
    let (x, y) = middle_of(&document, "img");
    mouse(&document, "pointermove", x, y);
    let image = document.query_selector("img").unwrap().unwrap();
    until("the image outlined", || {
        image.has_attribute("data-html-annotator-pick")
    })
    .await;
    until("its name", || {
        app.has(".pick-label") && app.text(".pick-label .name") == "img"
    })
    .await;
    // A region of an image can be drawn: the label says so, as readably as
    // it names the image.
    assert_eq!(app.text(".pick-label .pick-hint"), "drag for a region");
    let colour = |selector: &str| {
        web_sys::window()
            .unwrap()
            .get_computed_style(&app.find(selector))
            .unwrap()
            .unwrap()
            .get_property_value("color")
            .unwrap()
    };
    assert_eq!(
        colour(".pick-label .pick-hint"),
        colour(".pick-label .name")
    );
    // ↑ climbs to the figure, ↓ comes back down.
    let body: web_sys::EventTarget = document.body().unwrap().into();
    key(&body, "ArrowUp");
    until("the figure", || {
        app.text(".pick-label .name") == "figure#fig-plot"
    })
    .await;
    assert!(!image.has_attribute("data-html-annotator-pick"));
    assert!(!app.has(".pick-label .pick-hint"));
    key(&body, "ArrowDown");
    until("the image again", || app.text(".pick-label .name") == "img").await;
    key(&body, "ArrowUp");
    until("the figure again", || {
        app.text(".pick-label .name") == "figure#fig-plot"
    })
    .await;
    // A click takes it, and the editor opens on it.
    mouse(&document, "click", x, y);
    until("the editor", || app.has(".overlay.editor textarea")).await;
    assert!(
        app.text(".overlay.editor")
            .contains("figure #fig-plot: Figure 1: the plot")
    );
    assert!(!picking(&app, &document));
    assert!(!app.has(".pick-label"));
    assert_ne!(user_select(&document), "none");
    app.type_comment("Bigger, please.");
    app.press(".overlay.editor", "Save");
    until("the entry", || app.count(".sidebar .entry") == 1).await;
    assert_eq!(app.text(".sidebar .entry .badge.about"), "figure #fig-plot");
    assert_eq!(app.text(".sidebar .entry blockquote"), "Figure 1: the plot");
    // A margin round the figure, in the comment's colour.
    let figure = document.query_selector("figure").unwrap().unwrap();
    until("its margin", || {
        figure.has_attribute("data-html-annotator-element")
    })
    .await;
    // A click on it reads the comment.
    window
        .get_selection()
        .unwrap()
        .unwrap()
        .remove_all_ranges()
        .unwrap();
    release(&document, x, y);
    until("the popover", || {
        app.has(".overlay.popover") && app.text(".overlay.popover .comment") == "Bigger, please."
    })
    .await;
    // Written as the Recommendation's CSS selector.
    app.press(".export", "W3C annotations (.jsonld)");
    let (_, exported) = last_download().expect("a download");
    let exported: serde_json::Value = serde_json::from_str(&exported).unwrap();
    assert_eq!(
        exported["first"]["items"][0]["target"]["selector"],
        serde_json::json!([{"type": "CssSelector", "value": "#fig-plot"}])
    );
    // Opened again, it is found again.
    let (_, document) = app.open("figures.html", FIGURES).await;
    until("found again", || {
        app.count(".sidebar .entry") == 1
            && document
                .query_selector("figure[data-html-annotator-element]")
                .unwrap()
                .is_some()
    })
    .await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn e_picks_escape_gives_up_and_a_tap_takes_what_is_under_it() {
    let app = mount().await;
    let (_, document) = app.open("figures.html", FIGURES).await;
    let body: web_sys::EventTarget = document.body().unwrap().into();
    key(&body, "e");
    until("picking", || picking(&app, &document)).await;
    key(&body, "Escape");
    until("not picking", || !picking(&app, &document)).await;
    // On touch nothing hovers: the tap alone takes the element under it.
    key(&body, "e");
    until("picking again", || picking(&app, &document)).await;
    // A tap, which may wobble a pixel or two: no region.
    let (x, y) = middle_of(&document, "img");
    mouse(&document, "pointerdown", x, y);
    mouse(&document, "pointermove", x + 2.0, y + 2.0);
    mouse(&document, "pointerup", x + 2.0, y + 2.0);
    mouse(&document, "click", x + 2.0, y + 2.0);
    until("the editor", || app.has(".overlay.editor textarea")).await;
    assert!(app.text(".overlay.editor").contains("image"));
    assert!(
        app.text(".overlay.editor")
            .contains("Comment on an element")
    );
    app.press(".overlay.editor", "Cancel");
    forget_everything();
}

#[wasm_bindgen_test]
async fn a_note_on_the_whole_document_comes_first() {
    capture_downloads();
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(&app, &window, &document, "alphabet", "finite", "On a word").await;
    app.press(".sidebar .note", "Note on the whole document");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    assert!(
        app.text(".overlay.editor")
            .contains("Note on the whole document")
    );
    app.type_comment("Clear overall.");
    app.press(".overlay.editor", "Save");
    until("two entries", || app.count(".sidebar .entry") == 2).await;
    let first = &entries(&app)[0];
    assert_eq!(
        first
            .query_selector(".comment")
            .unwrap()
            .unwrap()
            .text_content()
            .as_deref(),
        Some("Clear overall.")
    );
    assert_eq!(
        first
            .query_selector(".badge.about")
            .unwrap()
            .unwrap()
            .text_content()
            .as_deref(),
        Some("whole document")
    );
    // First in the Markdown too, before any heading.
    app.press(".export", "Markdown (.md)");
    let (_, markdown) = last_download().expect("a download");
    assert!(markdown.find("Clear overall.").unwrap() < markdown.find("## Setup").unwrap());
    // And no part of the document selected.
    app.press(".export", "W3C annotations (.jsonld)");
    let (_, exported) = last_download().expect("a download");
    let exported: serde_json::Value = serde_json::from_str(&exported).unwrap();
    let note = &exported["first"]["items"][0];
    assert_eq!(note["body"]["value"], "Clear overall.");
    assert!(note["target"].get("selector").is_none());
    forget_everything();
}

#[wasm_bindgen_test]
async fn an_element_no_longer_there_is_listed_under_unanchored() {
    let app = mount().await;
    app.open("figures.html", FIGURES).await;
    let gone = serde_json::json!({
        "id": "urn:uuid:gone",
        "type": "Annotation",
        "bodyValue": "Lost figure.",
        "target": {
            "source": "ni:///sha-256;elsewhere",
            "selector": {"type": "CssSelector", "value": "#fig-gone"}
        }
    });
    import(&app, "gone.jsonld", &gone.to_string());
    until("the entry", || app.count(".sidebar .entry.unanchored") == 1).await;
    assert_eq!(
        app.text(".sidebar .entry.unanchored blockquote"),
        "#fig-gone"
    );
    forget_everything();
}

#[wasm_bindgen_test]
async fn a_drawing_is_picked_whole() {
    let app = mount().await;
    let (_, document) = app.open("figures.html", FIGURES).await;
    document
        .query_selector("#fig-chart")
        .unwrap()
        .unwrap()
        .scroll_into_view();
    let body: web_sys::EventTarget = document.body().unwrap().into();
    key(&body, "e");
    until("picking", || picking(&app, &document)).await;
    // Over a shape of the drawing, the drawing is outlined, named by its
    // class: an SVG element's `className` is no text to read as one.
    let (x, y) = middle_of(&document, "#fig-chart rect");
    mouse(&document, "pointermove", x, y);
    until("the drawing", || {
        app.has(".pick-label") && app.text(".pick-label .name") == "svg.chart"
    })
    .await;
    key(&body, "ArrowUp");
    until("its figure", || {
        app.text(".pick-label .name") == "figure#fig-chart"
    })
    .await;
    key(&body, "Escape");
    forget_everything();
}

// --------------------------------------------------- a region of an image

/// An image at a known place, with a border and padding: what it shows is
/// 200 by 100 pixels from (110, 110) of the frame.
const REGIONS: &str = "<!doctype html><html><head><meta charset=utf-8><title>Regions</title>\
<style>body{margin:0} #plot{position:absolute;left:100px;top:100px;width:200px;height:100px;\
border:5px solid #888;padding:5px;background:#ddd}</style></head>\
<body><h2>Plots</h2><p>Text before.</p>\
<img id=\"plot\" alt=\"A plot\" src=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='200' height='100'/%3E\">\
</body></html>";

/// The box `selector` draws in the app, in the frame's viewport.
fn in_frame(app: &Mounted<impl Sized>, selector: &str) -> (f64, f64, f64, f64) {
    let frame = app.find("iframe").get_bounding_client_rect();
    let rect = app.find(selector).get_bounding_client_rect();
    (
        rect.left() - frame.left(),
        rect.top() - frame.top(),
        rect.width(),
        rect.height(),
    )
}

#[wasm_bindgen_test]
async fn a_region_of_an_image_is_drawn_and_commented_on() {
    capture_downloads();
    let app = mount().await;
    let (window, document) = app.open("regions.html", REGIONS).await;
    let body: web_sys::EventTarget = document.body().unwrap().into();
    key(&body, "e");
    until("picking", || picking(&app, &document)).await;
    // From a quarter of what the image shows to three quarters, as a drag.
    mouse(&document, "pointermove", 160.0, 135.0);
    until("the image", || app.has(".pick-label .pick-hint")).await;
    mouse(&document, "pointerdown", 160.0, 135.0);
    mouse(&document, "pointermove", 200.0, 160.0);
    until("the rectangle", || app.has(".drawn")).await;
    assert_eq!(in_frame(&app, ".drawn"), (160.0, 135.0, 40.0, 25.0));
    mouse(&document, "pointermove", 260.0, 185.0);
    mouse(&document, "pointerup", 260.0, 185.0);
    // The click that ends it takes nothing more: not the whole image, nor
    // a link round it.
    assert!(!mouse(&document, "click", 260.0, 185.0));
    until("the editor", || app.has(".overlay.editor textarea")).await;
    assert!(!app.has(".drawn"));
    assert!(!picking(&app, &document));
    let editor = app.text(".overlay.editor");
    assert!(editor.contains("Comment on a region"), "{editor}");
    assert!(
        editor.contains("image #plot, 25–75% across, 25–75% down"),
        "{editor}"
    );
    app.type_comment("This bump is noise.");
    app.press(".overlay.editor", "Save");
    until("the entry", || app.count(".sidebar .entry") == 1).await;
    assert_eq!(
        app.text(".sidebar .entry .badge.about"),
        "region of image #plot"
    );
    assert_eq!(
        app.text(".sidebar .entry blockquote"),
        "image #plot, 25–75% across, 25–75% down"
    );
    // A box over the region, in the comment's colour; no margin round the
    // whole image.
    until("its box", || app.count(".regions .region") == 1).await;
    assert_eq!(
        in_frame(&app, ".regions .region"),
        (160.0, 135.0, 100.0, 50.0)
    );
    let image = document.get_element_by_id("plot").unwrap();
    assert!(!image.has_attribute("data-html-annotator-element"));
    let border = || {
        let style = web_sys::window()
            .unwrap()
            .get_computed_style(&app.find(".regions .region"))
            .unwrap()
            .unwrap();
        style.get_property_value("border-top-color").unwrap()
    };
    assert_ne!(border(), "rgb(28, 28, 36)");
    // A click in the region reads the comment, the box in focus; one on the
    // image beside it, nothing.
    window
        .get_selection()
        .unwrap()
        .unwrap()
        .remove_all_ranges()
        .unwrap();
    release(&document, 210.0, 160.0);
    until("the popover", || {
        app.has(".overlay.popover")
            && app.text(".overlay.popover .comment") == "This bump is noise."
    })
    .await;
    until("in focus", || app.has(".regions .region.focus")).await;
    assert_eq!(border(), "rgb(28, 28, 36)");
    release(&document, 280.0, 200.0);
    until("closed", || {
        !app.has(".overlay.popover") && !app.has(".regions .region.focus")
    })
    .await;
    // Written as the image's CSS selector refined by a media fragment.
    app.press(".export", "W3C annotations (.jsonld)");
    let (_, exported) = last_download().expect("a download");
    let exported: serde_json::Value = serde_json::from_str(&exported).unwrap();
    assert_eq!(
        exported["first"]["items"][0]["target"]["selector"],
        serde_json::json!([{
            "type": "CssSelector",
            "value": "#plot",
            "refinedBy": {
                "type": "FragmentSelector",
                "conformsTo": "http://www.w3.org/TR/media-frags/",
                "value": "xywh=percent:25,25,50,50"
            }
        }])
    );
    // And in Markdown by the image and where it lies in it.
    app.press(".export", "Markdown (.md)");
    let (_, markdown) = last_download().expect("a download");
    assert!(
        markdown.contains("> `#plot`, 25–75% across, 25–75% down\n\nThis bump is noise."),
        "{markdown}"
    );
    // Opened again, it is found again.
    app.open("regions.html", REGIONS).await;
    until("found again", || {
        app.count(".sidebar .entry") == 1 && app.count(".regions .region") == 1
    })
    .await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn escape_gives_up_a_region_half_drawn() {
    let app = mount().await;
    let (_, document) = app.open("regions.html", REGIONS).await;
    let body: web_sys::EventTarget = document.body().unwrap().into();
    key(&body, "e");
    until("picking", || picking(&app, &document)).await;
    mouse(&document, "pointerdown", 160.0, 135.0);
    mouse(&document, "pointermove", 220.0, 170.0);
    until("the rectangle", || app.has(".drawn")).await;
    key(&body, "Escape");
    until("given up", || {
        !picking(&app, &document) && !app.has(".drawn")
    })
    .await;
    // Lifted afterwards, the pointer takes nothing.
    mouse(&document, "pointerup", 220.0, 170.0);
    mouse(&document, "click", 220.0, 170.0);
    assert!(!app.has(".overlay.editor"));
    forget_everything();
}

// ------------------------------------------------------------------ replies

/// The text of everything `selector` finds, in order.
fn texts(app: &Mounted<impl Sized>, selector: &str) -> Vec<String> {
    let found = app.root.query_selector_all(selector).unwrap();
    (0..found.length())
        .filter_map(|i| found.get(i)?.text_content())
        .collect()
}

/// Whether there is a button labelled `label` in `within`.
fn has_button(app: &Mounted<impl Sized>, within: &str, label: &str) -> bool {
    texts(app, &format!("{within} button"))
        .iter()
        .any(|text| text.trim() == label)
}

/// The editor's Save button.
fn save_button(app: &Mounted<impl Sized>) -> Element {
    app.find(".overlay.editor button.primary")
}

/// Reply to the first entry of the sidebar with `text`.
async fn reply_in_sidebar(app: &Mounted<impl Sized>, text: &str) {
    let before = app.count(".sidebar .reply");
    app.press(".sidebar .entry > .actions", "Reply");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    app.type_comment(text);
    // Off while it said nothing, until the editor hears it does.
    until("saveable", || !off(save_button(app))).await;
    app.press(".overlay.editor", "Save");
    until("the reply", || app.count(".sidebar .reply") == before + 1).await;
}

#[wasm_bindgen_test]
async fn a_reply_is_written_under_the_comment_it_answers() {
    capture_downloads();
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(
        &app,
        &window,
        &document,
        "alphabet",
        "finite",
        "Finite how?",
    )
    .await;
    // From the comment's popover.
    let (x, y) = centre_of(&document, "alphabet");
    release(&document, x, y);
    until("the popover", || app.has(".overlay.popover")).await;
    app.press(".overlay.popover", "Reply");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    // It says what it answers, and has no colour of its own.
    assert_eq!(app.text(".overlay.editor .title"), "Reply");
    assert_eq!(app.text(".overlay.editor blockquote"), "Finite how?");
    assert!(!app.has(".overlay.editor .colours"));
    assert_eq!(
        app.find(".overlay.editor textarea")
            .get_attribute("aria-label")
            .as_deref(),
        Some("Reply")
    );
    // Empty, it is not saved: not by the button, which is off, nor by the
    // keys.
    assert!(off(save_button(&app)));
    chord(&app.find(".overlay.editor textarea").into(), "Enter", false);
    app.press(".overlay.editor", "Save");
    sleep(Duration::from_millis(50)).await;
    assert!(app.has(".overlay.editor textarea"));
    assert_eq!(app.count(".sidebar .reply"), 0);
    app.type_comment("Finite: its letters are listed in §1.");
    until("saveable", || !off(save_button(&app))).await;
    app.press(".overlay.editor", "Save");
    until("the reply", || app.count(".sidebar .entry .reply") == 1).await;
    // Under the comment, in its entry: still one entry.
    assert_eq!(app.count(".sidebar .entry"), 1);
    assert_eq!(app.text(".sidebar h2"), "1 annotation and 1 reply");
    assert_eq!(app.text(".sidebar .entry > .comment"), "Finite how?");
    assert_eq!(
        app.text(".sidebar .entry .reply .comment"),
        "Finite: its letters are listed in §1."
    );
    tip_is(&app, "Undo", "Undo the new reply (Ctrl+Z)").await;
    // A second, from the sidebar, after the first.
    reply_in_sidebar(&app, "Thanks.").await;
    assert_eq!(
        texts(&app, ".sidebar .entry .reply .comment"),
        ["Finite: its letters are listed in §1.", "Thanks."]
    );
    // Counted as the Markdown export counts them, below.
    assert_eq!(app.text(".sidebar h2"), "1 annotation and 2 replies");
    // The popover shows the thread.
    release(&document, x, y);
    until("the thread", || app.count(".overlay.popover .reply") == 2).await;
    assert_eq!(
        app.text(".overlay.popover > ol > li > .comment"),
        "Finite how?"
    );
    // Laid out as in the sidebar: the popover's own list is of annotations,
    // and what it gives them, a padding, a line between, a scroll, is not
    // for the replies in a thread.
    let window = web_sys::window().unwrap();
    for (selector, property) in [
        (".replies", "padding-left"),
        (".replies", "margin-top"),
        (".replies", "overflow-y"),
        (".reply + .reply", "padding-top"),
        (".reply + .reply", "border-top-style"),
    ] {
        assert_eq!(
            computed(
                &window,
                &app.find(&format!(".overlay.popover {selector}")),
                property
            ),
            computed(
                &window,
                &app.find(&format!(".sidebar {selector}")),
                property
            ),
            "{selector} {property}"
        );
    }
    key(&host().body().unwrap(), "Escape");
    until("closed", || !app.has(".overlay.popover")).await;
    // Written as the W3C says a reply is: an annotation `replying` to the
    // comment, by its IRI; each after the comment it answers.
    app.press(".export", "W3C annotations (.jsonld)");
    let (_, exported) = last_download().expect("a download");
    let value: serde_json::Value = serde_json::from_str(&exported).unwrap();
    let items = value["first"]["items"].as_array().unwrap();
    assert_eq!(value["total"], 3);
    assert_eq!(items[0]["body"]["value"], "Finite how?");
    let answered = items[0]["id"].clone();
    for (item, said) in items[1..]
        .iter()
        .zip(["Finite: its letters are listed in §1.", "Thanks."])
    {
        assert_eq!(item["motivation"], "replying");
        assert_eq!(item["target"], answered);
        assert_eq!(item["body"]["value"], said);
        assert_eq!(item["body"]["purpose"], "replying");
    }
    // In Markdown, a list under the comment.
    app.press(".export", "Markdown (.md)");
    let (_, markdown) = last_download().expect("a download");
    assert!(
        markdown.contains("\n> alphabet be finite\n\nFinite how? — "),
        "{markdown}"
    );
    assert!(
        markdown.contains("\n\n- Finite: its letters are listed in §1. — "),
        "{markdown}"
    );
    assert!(markdown.contains("\n- Thanks. — "), "{markdown}");
    assert!(
        markdown.contains("1 annotation and 2 replies"),
        "{markdown}"
    );
    // Opened again, the thread is kept.
    app.open("toy.html", DOCUMENT).await;
    until("kept", || {
        app.count(".sidebar .entry") == 1 && app.count(".sidebar .entry .reply") == 2
    })
    .await;
    forget_everything();
}

#[wasm_bindgen_test]
async fn a_reply_is_edited_and_deleted_as_a_comment_is_and_a_thread_goes_whole() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(
        &app,
        &window,
        &document,
        "alphabet",
        "finite",
        "Finite how?",
    )
    .await;
    reply_in_sidebar(&app, "First reply.").await;
    reply_in_sidebar(&app, "Second reply.").await;
    // Edited where it is, in the editor of a reply.
    app.press(".sidebar .reply", "Edit");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    assert_eq!(app.text(".overlay.editor .title"), "Edit reply");
    assert_eq!(app.text(".overlay.editor blockquote"), "Finite how?");
    assert!(!app.has(".overlay.editor .colours"));
    let area: web_sys::HtmlTextAreaElement = app.find(".overlay.editor textarea").unchecked_into();
    assert_eq!(area.value(), "First reply.");
    // Emptied, it is not saved: not by the button, which is off, nor by
    // the keys.
    app.type_comment("  ");
    until("off", || off(save_button(&app))).await;
    chord(&app.find(".overlay.editor textarea").into(), "Enter", false);
    sleep(Duration::from_millis(50)).await;
    assert!(app.has(".overlay.editor textarea"));
    assert_eq!(app.text(".sidebar .reply .comment"), "First reply.");
    app.type_comment("First reply, revised.");
    until("on", || !off(save_button(&app))).await;
    app.press(".overlay.editor", "Save");
    until("revised", || {
        texts(&app, ".sidebar .reply .comment") == ["First reply, revised.", "Second reply."]
    })
    .await;
    tip_is(&app, "Undo", "Undo the change to a reply (Ctrl+Z)").await;
    // Deleted alone, on the second press.
    app.press(".sidebar .reply", "Delete");
    until("asked", || {
        app.text(".sidebar .reply").contains("Confirm delete")
    })
    .await;
    app.press(".sidebar .reply", "Confirm delete");
    until("gone", || app.count(".sidebar .reply") == 1).await;
    assert_eq!(app.text(".sidebar .reply .comment"), "Second reply.");
    assert_eq!(app.text(".sidebar .entry > .comment"), "Finite how?");
    tip_is(&app, "Undo", "Undo the deletion of a reply (Ctrl+Z)").await;
    // The comment takes its replies with it, as its button says once
    // pressed: one step to undo.
    app.press(".sidebar .entry > .actions", "Delete");
    until("asked", || {
        has_button(&app, ".sidebar .entry > .actions", "Delete with its reply")
    })
    .await;
    app.press(".sidebar .entry > .actions", "Delete with its reply");
    until("all gone", || app.count(".sidebar .entry") == 0).await;
    assert_eq!(app.text(".sidebar h2"), "No annotations yet");
    tip_is(&app, "Undo", "Undo the deletion of a thread (Ctrl+Z)").await;
    click(history_button(&app, "Undo"));
    until("back whole", || {
        app.count(".sidebar .entry") == 1
            && texts(&app, ".sidebar .reply .comment") == ["Second reply."]
    })
    .await;
    // A reply's buttons show as the entry's own do: to a device without
    // hover always, as headless Chrome is, and else on hover and to the
    // keyboard in the entry, since what is hidden cannot take the focus.
    let window = web_sys::window().unwrap();
    let edit = app.find(".sidebar .reply .actions button");
    let hovers = !window
        .match_media("(hover: none)")
        .unwrap()
        .is_some_and(|query| query.matches());
    let before = if hovers { "hidden" } else { "visible" };
    assert_eq!(computed(&window, &edit, "visibility"), before);
    app.find(".sidebar .entry")
        .unchecked_into::<HtmlElement>()
        .focus()
        .unwrap();
    until("shown", || {
        computed(&window, &edit, "visibility") == "visible"
    })
    .await;
    // Replying to a comment that goes meanwhile, by a redo here, closes the
    // editor and gives back what was written.
    reply_editor(&app).await;
    app.type_comment("Lost words.");
    click(history_button(&app, "Redo"));
    until("closed", || !app.has(".overlay.editor")).await;
    assert_eq!(app.count(".sidebar .entry"), 0);
    assert!(
        app.text(".notice").starts_with(
            "The annotation you were replying to is gone. Your reply was: Lost words. "
        ),
        "{}",
        app.text(".notice")
    );
    forget_everything();
}

/// Open the editor of a reply to the sidebar's first entry.
async fn reply_editor(app: &Mounted<impl Sized>) {
    app.press(".sidebar .entry > .actions", "Reply");
    until("the editor", || app.has(".overlay.editor textarea")).await;
}

#[wasm_bindgen_test]
async fn a_reply_whose_annotation_is_not_here_is_listed_apart_until_it_is() {
    let app = mount().await;
    app.open("toy.html", DOCUMENT).await;
    // Someone's reply to a highlight, come alone.
    let reply = serde_json::json!({
        "id": "urn:uuid:reply",
        "type": "Annotation",
        "motivation": "replying",
        "created": "2026-12-16T10:00:00Z",
        "creator": {"type": "Person", "name": "Ana"},
        "body": {"type": "TextualBody", "value": "Why this one?", "purpose": "replying"},
        "target": "urn:uuid:highlight"
    });
    import(&app, "reply.jsonld", &reply.to_string());
    until("listed apart", || {
        app.count(".sidebar .entry.unanchored") == 1
    })
    .await;
    assert!(app.text(".sidebar h3").starts_with("Unanchored (1)"));
    assert_eq!(
        app.text(".sidebar .entry.unanchored blockquote"),
        "A reply to an annotation that is not here"
    );
    assert_eq!(
        app.text(".sidebar .entry.unanchored > .comment"),
        "Why this one?"
    );
    // A reply to it would be as lost.
    assert!(has_button(
        &app,
        ".sidebar .entry.unanchored > .actions",
        "Edit"
    ));
    assert!(!has_button(
        &app,
        ".sidebar .entry.unanchored > .actions",
        "Reply"
    ));
    // The highlight comes too: the reply is in its thread. A highlight can
    // be replied to, as a comment can.
    let highlight = serde_json::json!({
        "id": "urn:uuid:highlight",
        "type": "Annotation",
        "motivation": "highlighting",
        "target": {
            "source": "ni:///sha-256;elsewhere",
            "selector": {"type": "TextQuoteSelector", "exact": "alphabet"}
        }
    });
    import(&app, "highlight.jsonld", &highlight.to_string());
    until("in its thread", || {
        app.count(".sidebar .entry") == 1 && app.count(".sidebar .entry .reply") == 1
    })
    .await;
    assert!(!app.has(".sidebar .entry.unanchored"));
    assert_eq!(app.text(".sidebar .entry > .comment"), "Highlight");
    assert_eq!(app.text(".sidebar .entry .reply .comment"), "Why this one?");
    assert!(
        app.text(".sidebar .entry .reply .meta")
            .contains("Ana · 2026-12-16")
    );
    assert!(has_button(&app, ".sidebar .entry > .actions", "Reply"));
    forget_everything();
}

// ----------------------------------------------------------- written texts

#[wasm_bindgen_test]
async fn a_comment_and_a_reply_in_markdown_are_shown_formatted() {
    let app = mount().await;
    let (window, document) = app.open("toy.html", DOCUMENT).await;
    comment_on(
        &app,
        &window,
        &document,
        "alphabet",
        "finite",
        "Is it **finite**, as in $|A| < \\infty$?\nSee [the setup](https://example.org/setup).",
    )
    .await;
    // In the sidebar: emphasis, a formula as MathML, the line break as
    // typed, and a link that opens apart.
    let comment = app.find(".sidebar .entry > .comment");
    assert_eq!(
        comment.get_attribute("data-format").as_deref(),
        Some("markdown")
    );
    assert_eq!(app.text(".sidebar .entry .comment strong"), "finite");
    assert_eq!(
        app.find(".sidebar .entry .comment math")
            .namespace_uri()
            .as_deref(),
        Some("http://www.w3.org/1998/Math/MathML")
    );
    assert!(app.has(".sidebar .entry .comment br"));
    let link = app.find(".sidebar .entry .comment a");
    assert_eq!(
        link.get_attribute("href").as_deref(),
        Some("https://example.org/setup")
    );
    assert_eq!(link.get_attribute("target").as_deref(), Some("_blank"));
    // The popover shows it so too, and the editor as it was typed.
    let (x, y) = centre_of(&document, "alphabet");
    release(&document, x, y);
    until("the popover", || app.has(".overlay.popover")).await;
    assert_eq!(app.text(".overlay.popover .comment strong"), "finite");
    app.press(".overlay.popover", "Edit");
    until("the editor", || app.has(".overlay.editor textarea")).await;
    let area: web_sys::HtmlTextAreaElement = app.find(".overlay.editor textarea").unchecked_into();
    assert!(area.value().starts_with("Is it **finite**, as in $|A|"));
    app.press(".overlay.editor", "Cancel");
    until("no editor", || !app.has(".overlay.editor")).await;
    // A reply, in Markdown too.
    reply_in_sidebar(&app, "- yes\n- *and* no").await;
    assert_eq!(app.count(".sidebar .reply .comment li"), 2);
    assert_eq!(app.text(".sidebar .reply .comment li em"), "and");
    forget_everything();
}

#[wasm_bindgen_test]
async fn another_tool_s_texts_are_shown_with_their_purposes_and_its_html_safely() {
    let app = mount().await;
    app.open("toy.html", DOCUMENT).await;
    let file = serde_json::json!([{
        "id": "urn:uuid:another-tool",
        "type": "Annotation",
        "motivation": "questioning",
        "body": [
            {
                "type": "TextualBody",
                "format": "text/html",
                "purpose": "commenting",
                "value": "<p onclick=\"window.ran = 'onclick'\">Look <b>here</b>\
                          <script>window.ran = 'script'</script>\
                          <img src=\"https://example.invalid/pixel.png\" alt=\"a pixel\" \
                          onerror=\"window.ran = 'onerror'\"></p>"
            },
            {
                "type": "TextualBody",
                "format": "text/markdown",
                "purpose": "questioning",
                "value": "Why *finite*?"
            },
            {"type": "TextualBody", "purpose": "tagging", "value": "alphabet"}
        ],
        "target": {
            "source": "https://example.org/toy.html",
            "selector": {"type": "TextQuoteSelector", "exact": "Let the alphabet be finite."}
        }
    }]);
    import(&app, "another-tool.jsonld", &file.to_string());
    until("the entry", || app.count(".sidebar .entry") == 1).await;
    // Its HTML, through the allow-list: the bold kept, the script and the
    // image's handler gone, the image a link by its description.
    assert_eq!(app.text(".sidebar .entry > .comment b"), "here");
    assert!(!app.has(".sidebar script, .sidebar img"));
    assert!(
        !app.find(".sidebar .entry > .comment p")
            .has_attribute("onclick")
    );
    assert_eq!(app.text(".sidebar .entry > .comment .image"), "a pixel");
    // Its question and its tag, each labelled, the question in Markdown.
    assert_eq!(
        texts(&app, ".sidebar .entry .purposed .purpose"),
        ["Question", "Tag"]
    );
    assert_eq!(app.text(".sidebar .entry .purposed em"), "finite");
    assert_eq!(
        texts(&app, ".sidebar .entry .purposed .written"),
        ["Why finite?", "alphabet"]
    );
    // Nothing of it ran.
    sleep(Duration::from_millis(200)).await;
    let ran = js_sys::Reflect::get(&web_sys::window().unwrap(), &"ran".into()).unwrap();
    assert!(ran.is_undefined(), "{ran:?} ran");
    forget_everything();
}
