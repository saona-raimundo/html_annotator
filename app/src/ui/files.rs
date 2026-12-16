//! Annotations in and out: the W3C export (F5), the Markdown export (F6),
//! import and merge (F7), the export for an LLM and its answer pasted back,
//! and the copy kept in this browser.
//!
//! Both exports list the annotations in reading order, as the sidebar does,
//! so that a diff between two exports of the same document follows the
//! document. The copy in `localStorage` is a convenience, keyed by the hash
//! of the document's bytes; it never replaces an explicit export, which is
//! what a reader keeps and sends.

use html_annotator::{Annotation, Merged, collection, embed, export, import, llm, markdown, merge};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use super::{Ui, now, settings, uuid};

/// Where the copy of a document's annotations is kept, by its hash.
fn key(hash: &str) -> String {
    format!("html-annotator/annotations/{hash}")
}

impl Ui {
    /// The document's title, or its file name when it has none.
    fn label(&self) -> String {
        let title = self.title().unwrap_or_default();
        if !title.trim().is_empty() {
            return title.trim().to_string();
        }
        self.opened
            .with_untracked(|opened| opened.as_ref().map(|o| o.name.clone()))
            .unwrap_or_default()
    }

    /// `name.html` becomes `name.<ending>`.
    fn file_name(&self, ending: &str) -> String {
        let name = self
            .opened
            .with_untracked(|opened| opened.as_ref().map(|o| o.name.clone()))
            .unwrap_or_else(|| "annotations".to_string());
        let stem = name
            .strip_suffix(".html")
            .or_else(|| name.strip_suffix(".htm"))
            .unwrap_or(&name);
        format!("{stem}.{ending}")
    }

    /// Every annotation as one `AnnotationCollection`, in reading order,
    /// each followed by the replies in its thread.
    pub fn jsonld(&self) -> Option<String> {
        let reading = self.reading.get_untracked()?;
        let label = format!("Annotations on «{}»", self.label());
        self.annotations.with_untracked(|annotations| {
            let ordered: Vec<Annotation> = self
                .placed(annotations, &reading)
                .into_iter()
                .flat_map(|placed| std::iter::once(placed.annotation).chain(placed.replies))
                .cloned()
                .collect();
            let collection = export(&ordered, uuid(), uuid(), Some(label));
            serde_json::to_string_pretty(&collection).ok()
        })
    }

    /// The human-readable export, formulas as TeX.
    pub fn markdown(&self) -> Option<String> {
        let reading = self.reading.get_untracked()?;
        let exported = html_annotator::date(&now()).unwrap_or_default();
        let title = self.label();
        Some(self.annotations.with_untracked(|annotations| {
            let placed = self.placed(annotations, &reading);
            markdown::render(
                &placed,
                &reading.projection,
                &reading.outline,
                &title,
                &exported,
            )
        }))
    }

    pub fn download_jsonld(&self) {
        if let Some(text) = self.jsonld() {
            download(
                &self.file_name("annotations.jsonld"),
                collection::MEDIA_TYPE,
                &text,
            );
        }
    }

    pub fn download_markdown(&self) {
        if let Some(text) = self.markdown() {
            download(
                &self.file_name("annotations.md"),
                "text/markdown;charset=utf-8",
                &text,
            );
        }
    }

    pub fn copy_markdown(&self) {
        let Some(text) = self.markdown() else {
            return;
        };
        let ui = *self;
        spawn_local(async move {
            let Some(window) = web_sys::window() else {
                return;
            };
            let copied = JsFuture::from(window.navigator().clipboard().write_text(&text)).await;
            ui.notice.set(Some(match copied {
                Ok(_) => "The Markdown is on the clipboard.".to_string(),
                Err(_) => "The browser did not allow copying; download it instead.".to_string(),
            }));
        });
    }

    /// The export for an LLM: the document as Markdown, the commented
    /// passages marked, their threads, and the reader's instructions ending
    /// with the replies to fill in, each with an id minted here.
    pub fn llm(&self) -> Option<llm::Export> {
        let reading = self.reading.get_untracked()?;
        let instructions = self
            .settings
            .with_untracked(|s| s.instructions().to_string());
        let title = self.label();
        let exported = now();
        Some(self.annotations.with_untracked(|annotations| {
            let placed = self.placed(annotations, &reading);
            llm::render(
                &placed,
                &reading.projection,
                &reading.outline,
                &title,
                &instructions,
                &exported,
                uuid,
            )
        }))
    }

    pub fn download_llm(&self) {
        if let Some(export) = self.llm() {
            download(
                &self.file_name("llm.md"),
                "text/markdown;charset=utf-8",
                &export.text,
            );
            self.notice.set(Some(llm_notice(&export, "saved")));
        }
    }

    pub fn copy_llm(&self) {
        let Some(export) = self.llm() else {
            return;
        };
        let ui = *self;
        spawn_local(async move {
            let Some(window) = web_sys::window() else {
                return;
            };
            let copied =
                JsFuture::from(window.navigator().clipboard().write_text(&export.text)).await;
            ui.notice.set(Some(match copied {
                Ok(_) => llm_notice(&export, "on the clipboard"),
                Err(_) => "The browser did not allow copying; download it instead.".to_string(),
            }));
        });
    }

    /// Text pasted into the app, outside its fields: annotations, such as
    /// a model's answer to the export for an LLM, in a code block or not.
    pub fn pasted(&self, text: &str) {
        self.import_text("the pasted text", llm::unfence(text));
    }

    /// Merge the annotations in `text` into these, by id, and say what
    /// happened. They are anchored again with everything else: an annotation
    /// from another version of the document finds its text by its quote, or
    /// lands under Unanchored.
    pub fn import_text(&self, name: &str, text: &str) {
        let imported = match import(text) {
            Ok(imported) => imported,
            Err(e) => {
                self.notice
                    .set(Some(format!("Could not import {name}: {e}.")));
                return;
            }
        };
        let found = imported.annotations.len();
        let mangled = imported
            .annotations
            .iter()
            .filter(|annotation| annotation.comment().is_some_and(llm::mangled))
            .count();
        let merged = self
            .annotations
            .try_update(|annotations| merge(annotations, imported.annotations))
            .unwrap_or_default();
        let mut notice = imported_notice(name, found, merged);
        match mangled {
            0 => {}
            1 => notice.push_str(
                " One holds control characters, as TeX does in JSON when its backslashes \
                 are not doubled: check it.",
            ),
            n => notice.push_str(&format!(
                " {n} hold control characters, as TeX does in JSON when its backslashes \
                 are not doubled: check them."
            )),
        }
        if !imported.problems.is_empty() {
            let shown: Vec<String> = imported
                .problems
                .iter()
                .take(3)
                .map(ToString::to_string)
                .collect();
            let more = imported.problems.len().saturating_sub(shown.len());
            notice.push_str(&format!(
                " {} could not be read: {}{}.",
                imported.problems.len(),
                shown.join("; "),
                if more > 0 {
                    format!("; and {more} more")
                } else {
                    String::new()
                }
            ));
        }
        self.notice.set(Some(notice));
    }

    /// Bring back what this browser kept for the document with `hash`, and
    /// what the file itself carried, once per document opened.
    pub(super) fn restore(&self, hash: &str) {
        if self.restored.get_untracked().as_deref() == Some(hash) {
            return;
        }
        if self.settings.with_untracked(|s| s.autosave)
            && let Some(text) = settings::read(&key(hash))
            && let Ok(kept) = import(&text)
        {
            self.annotations.update(|annotations| {
                merge(annotations, kept.annotations);
            });
        }
        let carried = self.opened.with_untracked(|opened| {
            opened
                .as_ref()
                .and_then(|o| o.carried.clone().map(|json| (o.name.clone(), json)))
        });
        if let Some((name, json)) = carried {
            self.import_text(&name, &json);
        }
        self.restored.set(Some(hash.to_string()));
    }

    /// The document as it was opened, with every annotation embedded: still
    /// one HTML file to send, and pure W3C data inside it.
    pub fn download_html(&self) {
        let Some(json) = self.jsonld() else {
            return;
        };
        let Some(bytes) = self
            .opened
            .with_untracked(|opened| opened.as_ref().map(|o| o.bytes.clone()))
        else {
            return;
        };
        download_bytes(
            &self.file_name("annotated.html"),
            "text/html;charset=utf-8",
            &embed::embed(&bytes, &json),
        );
    }

    /// Keep `annotations` for the document with `hash`, or forget it when
    /// there are none.
    pub(super) fn keep(&self, hash: &str, annotations: &[Annotation]) {
        if annotations.is_empty() {
            settings::remove(&key(hash));
            return;
        }
        let collection = export(annotations, uuid(), uuid(), None);
        if let Ok(text) = serde_json::to_string(&collection) {
            settings::write(&key(hash), &text);
        }
    }

    /// Forget what this browser kept for the open document. The annotations
    /// on screen stay until the document is closed.
    pub fn forget(&self) {
        if let Some(hash) = self
            .opened
            .with_untracked(|opened| opened.as_ref().map(|o| o.hash.clone()))
        {
            settings::remove(&key(&hash));
            self.notice.set(Some(
                "This browser no longer keeps this document's annotations.".to_string(),
            ));
        }
    }
}

fn imported_notice(name: &str, found: usize, merged: Merged) -> String {
    let what = match found {
        0 => return format!("{name} holds no annotations."),
        1 => "1 annotation".to_string(),
        n => format!("{n} annotations"),
    };
    let mut parts = Vec::new();
    if merged.added > 0 {
        parts.push(format!("{} new", merged.added));
    }
    if merged.updated > 0 {
        parts.push(format!("{} updated", merged.updated));
    }
    if merged.kept > 0 {
        parts.push(format!("{} already here", merged.kept));
    }
    if merged.empty > 0 {
        parts.push(format!("{} empty, left out", merged.empty));
    }
    if merged.refused > 0 {
        parts.push(format!(
            "{} refused, as a reply under another annotation's id or to itself",
            merged.refused
        ));
    }
    format!("Imported {what} from {name}: {}.", parts.join(", "))
}

/// What the export for an LLM holds, once it is `done`, and what to do
/// with the model's answer.
fn llm_notice(export: &llm::Export, done: &str) -> String {
    let threads = match export.threads {
        0 => return format!("The export for an LLM is {done}. No comment in it awaits a reply."),
        1 => "1 thread".to_string(),
        n => format!("{n} threads"),
    };
    let open = match export.open {
        0 => "none awaits a reply".to_string(),
        1 => "1 awaits a reply".to_string(),
        n => format!("{n} await a reply"),
    };
    format!(
        "The export for an LLM is {done}: {threads}, {open}. \
         Paste the model's answer here to bring its replies in."
    )
}

/// Hand `text` to the browser as a file, without a round trip to a server.
fn download(file_name: &str, mime: &str, text: &str) {
    hand_over(file_name, mime, &JsValue::from_str(text));
}

/// Hand `bytes` to the browser as a file, exactly as they are.
fn download_bytes(file_name: &str, mime: &str, bytes: &[u8]) {
    hand_over(file_name, mime, &js_sys::Uint8Array::from(bytes));
}

fn hand_over(file_name: &str, mime: &str, contents: &JsValue) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let parts = js_sys::Array::of1(contents);
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_buffer_source_sequence_and_options(&parts, &options)
    else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(element) = document.create_element("a") {
        let anchor: web_sys::HtmlAnchorElement = element.unchecked_into();
        anchor.set_href(&url);
        anchor.set_download(file_name);
        anchor.click();
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}
