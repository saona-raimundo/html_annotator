//! Opening a folder: a document, and the files it refers to beside it.
//!
//! The frame is given a copy of the document whose references to files of
//! the folder, and its stylesheets' references, are `blob:` URLs of those
//! files (core: `folder`). The copy only shows: what was read from disk
//! stays what is hashed, annotated and saved, so the same report opened
//! alone or in its folder is the same document. Its Text nodes are those of
//! the original, attributes and stylesheets aside, so its projection is too.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use html_annotator::folder::{resolve, rewrite_css, rewrite_srcset};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Document, Element, File, Node};

use super::{Ui, timestamp};

#[wasm_bindgen]
extern "C" {
    /// A file picked with its folder. `webkitRelativePath` is in every
    /// browser and in no web-sys binding.
    #[wasm_bindgen(extends = File)]
    type FolderFile;

    /// Where the file lies in the folder, the folder's own name first.
    #[wasm_bindgen(method, getter = webkitRelativePath)]
    fn webkit_relative_path(this: &FolderFile) -> String;
}

/// The files of a folder, by their path in it.
pub struct Folder {
    files: HashMap<String, File>,
    /// Every stylesheet's text, read ahead, so that rewriting is synchronous.
    stylesheets: HashMap<String, String>,
}

/// The `blob:` URLs made for one document, revoked when it closes.
pub struct Resources(Vec<String>);

impl Drop for Resources {
    fn drop(&mut self) {
        for url in &self.0 {
            let _ = web_sys::Url::revoke_object_url(url);
        }
    }
}

/// The elements and attributes that name a file the page loads, rather
/// than one it links to. `<link>` only as a stylesheet or an icon: a
/// canonical URL must stay as written, since it names the document.
const REFERENCES: &[(&str, &str)] = &[
    (
        "img[src], source[src], script[src], video[src], audio[src], track[src], embed[src], iframe[src], input[type=image i][src]",
        "src",
    ),
    ("img[srcset], source[srcset]", "srcset"),
    ("video[poster]", "poster"),
    ("object[data]", "data"),
    ("link[href]:is([rel~=stylesheet i], [rel~=icon i])", "href"),
    ("image[href], use[href], feImage[href]", "href"),
    ("image, use, feImage", "xlink:href"),
];

/// A file picked with its folder, and its path inside it: what
/// `webkitRelativePath` says, less the folder's own name, which every path
/// begins with.
pub fn in_folder(file: File) -> (String, File) {
    let path = file.unchecked_ref::<FolderFile>().webkit_relative_path();
    let path = match path.split_once('/') {
        Some((_, inside)) => inside.to_string(),
        None => file.name(),
    };
    (path, file)
}

impl Folder {
    /// The folder of `files`, each with its path inside it: picked as a
    /// folder (`in_folder`), dropped as one (`incoming::files_in`), or
    /// picked or dropped side by side.
    pub async fn read(files: Vec<(String, File)>) -> Folder {
        let files: HashMap<String, File> = files.into_iter().collect();
        let mut stylesheets = HashMap::new();
        for (path, file) in &files {
            if path.to_ascii_lowercase().ends_with(".css")
                && let Ok(text) = JsFuture::from(file.text()).await
                && let Some(text) = text.as_string()
            {
                stylesheets.insert(path.clone(), text);
            }
        }
        Folder { files, stylesheets }
    }

    /// The documents to choose from: the HTML files at the top of the
    /// folder, or every one when none is there. A Quarto report's folder
    /// holds one at the top, and pages of its libraries further down.
    pub fn documents(&self) -> Vec<String> {
        let mut documents: Vec<String> = self
            .files
            .keys()
            .filter(|path| {
                let lower = path.to_ascii_lowercase();
                lower.ends_with(".html") || lower.ends_with(".htm")
            })
            .cloned()
            .collect();
        if documents.iter().any(|path| !path.contains('/')) {
            documents.retain(|path| !path.contains('/'));
        }
        documents.sort();
        documents
    }

    pub fn file(&self, path: &str) -> Option<&File> {
        self.files.get(path)
    }

    /// What the frame shows of the document at `path`, whose text is
    /// `html`: every reference to a file of the folder made a `blob:` URL.
    /// `None` when the document cannot be parsed to rewrite.
    pub fn show(&self, path: &str, html: &str) -> Option<(String, Resources)> {
        let document = web_sys::DomParser::new()
            .ok()?
            .parse_from_string(html, web_sys::SupportedType::TextHtml)
            .ok()?;
        let mut urls = Urls {
            folder: self,
            made: HashMap::new(),
            making: HashSet::new(),
        };
        for (selector, attribute) in REFERENCES {
            for element in elements(&document, selector) {
                let Some(value) = element.get_attribute(attribute) else {
                    continue;
                };
                let rewritten = if *attribute == "srcset" {
                    rewrite_srcset(&value, |reference| urls.of(path, reference))
                } else {
                    match urls.of(path, &value) {
                        Some(url) => url,
                        None => continue,
                    }
                };
                let _ = element.set_attribute(attribute, &rewritten);
            }
        }
        for style in elements(&document, "style") {
            let css = style.text_content().unwrap_or_default();
            style.set_text_content(Some(&rewrite_css(&css, |reference| {
                urls.of(path, reference)
            })));
        }
        for element in elements(&document, "[style]") {
            let css = element.get_attribute("style").unwrap_or_default();
            let _ = element.set_attribute(
                "style",
                &rewrite_css(&css, |reference| urls.of(path, reference)),
            );
        }
        Some((
            serialize(&document),
            Resources(urls.made.into_values().collect()),
        ))
    }
}

/// The `blob:` URLs of one document's files, each made once.
struct Urls<'a> {
    folder: &'a Folder,
    made: HashMap<String, String>,
    /// Stylesheets being rewritten, so that an `@import` cycle ends.
    making: HashSet<String>,
}

impl Urls<'_> {
    /// The URL to write for `reference`, made from the file at `from`.
    fn of(&mut self, from: &str, reference: &str) -> Option<String> {
        let (path, fragment) = resolve(from, reference)?;
        Some(self.url(&path)? + &fragment)
    }

    fn url(&mut self, path: &str) -> Option<String> {
        if let Some(url) = self.made.get(path) {
            return Some(url.clone());
        }
        let folder = self.folder;
        let url = if let Some(css) = folder.stylesheets.get(path) {
            if !self.making.insert(path.to_string()) {
                return None;
            }
            let css = rewrite_css(css, |reference| self.of(path, reference));
            self.making.remove(path);
            // A stylesheet must say it is one, or a standards-mode
            // document ignores it.
            let parts = js_sys::Array::of1(&JsValue::from_str(&css));
            let options = web_sys::BlobPropertyBag::new();
            options.set_type("text/css");
            let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
            web_sys::Url::create_object_url_with_blob(&blob).ok()?
        } else {
            web_sys::Url::create_object_url_with_blob(folder.files.get(path)?).ok()?
        };
        self.made.insert(path.to_string(), url.clone());
        Some(url)
    }
}

fn elements(document: &Document, selector: &str) -> Vec<Element> {
    document
        .query_selector_all(selector)
        .map(|list| {
            (0..list.length())
                .filter_map(|i| list.get(i))
                .filter(|node| node.node_type() == Node::ELEMENT_NODE)
                .map(|node| node.unchecked_into())
                .collect()
        })
        .unwrap_or_default()
}

/// The document as HTML again, with its doctype as it was, public and
/// system identifiers included: they decide between standards and quirks
/// mode, and with it the layout.
fn serialize(document: &Document) -> String {
    let mut html = String::new();
    let children = document.child_nodes();
    for node in (0..children.length()).filter_map(|i| children.get(i)) {
        match node.node_type() {
            Node::DOCUMENT_TYPE_NODE => {
                let doctype: &web_sys::DocumentType = node.unchecked_ref();
                let (public, system) = (doctype.public_id(), doctype.system_id());
                html.push_str("<!DOCTYPE ");
                html.push_str(&doctype.name());
                if !public.is_empty() {
                    html.push_str(&format!(" PUBLIC \"{public}\""));
                    if !system.is_empty() {
                        html.push_str(&format!(" \"{system}\""));
                    }
                } else if !system.is_empty() {
                    html.push_str(&format!(" SYSTEM \"{system}\""));
                }
                html.push_str(">\n");
            }
            Node::COMMENT_NODE => {
                html.push_str(&format!(
                    "<!--{}-->\n",
                    node.text_content().unwrap_or_default()
                ));
            }
            Node::ELEMENT_NODE => html.push_str(&node.unchecked_ref::<Element>().outer_html()),
            _ => {}
        }
    }
    html
}

impl Ui {
    /// Open the folder of `files`: its only document, or ask which.
    pub(super) fn open_folder(&self, files: Vec<(String, File)>) {
        let ui = *self;
        spawn_local(async move {
            let folder = Folder::read(files).await;
            let documents = folder.documents();
            ui.folder.set_value(Some(Rc::new(folder)));
            match documents.as_slice() {
                [] => ui.notice.set(Some(
                    "This folder holds no HTML document to open.".to_string(),
                )),
                [only] => ui.open_in_folder(only.clone()),
                _ => ui.choices.set(documents),
            }
        });
    }

    /// Open the document at `path` of the folder opened last.
    pub(super) fn open_in_folder(&self, path: String) {
        let ui = *self;
        let Some(file) = self
            .folder
            .with_value(|folder| folder.as_ref().and_then(|f| f.file(&path).cloned()))
        else {
            return;
        };
        self.choices.set(Vec::new());
        spawn_local(async move {
            let name = file.name();
            let modified = timestamp(file.last_modified() as i64);
            match JsFuture::from(file.array_buffer()).await {
                Ok(buffer) => ui.show(
                    name,
                    js_sys::Uint8Array::new(&buffer).to_vec(),
                    modified,
                    Some(path),
                ),
                Err(_) => ui.notice.set(Some(format!("Could not read {name}."))),
            }
        });
    }
}

/// Which document of the folder to open, when it holds several.
#[component]
pub fn Chooser() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <div class="chooser">
            <h2>"Which document?"</h2>
            <p>"There are several. The other files serve the one you open."</p>
            <ul>
                {move || {
                    ui.choices
                        .get()
                        .into_iter()
                        .map(|path| {
                            let open = path.clone();
                            view! {
                                <li>
                                    <button on:click=move |_| ui.open_in_folder(open.clone())>
                                        {path}
                                    </button>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
            <button on:click=move |_| {
                ui.choices.set(Vec::new());
                ui.pending.set_value(Vec::new());
            }>"Cancel"</button>
        </div>
    }
}
