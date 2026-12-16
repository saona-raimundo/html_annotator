//! What comes into the app: documents, folders and annotation files, chosen
//! under + in the bar or dropped anywhere on the app or on the document.
//!
//! The browser's file dialog picks files or a folder, never both, so + has
//! *Files…* and *Folder…*; a drop carries either. Files are each taken for
//! what they are. An HTML document opens in place of the one open, and any
//! other files given with it are its folder, so that a figure picked beside
//! its report shows; several documents are asked between, as a folder's are.
//! Annotation files are added to the document they came with, or, alone, to
//! the one open. So is text pasted outside the app's fields: a model's answer
//! to the export for an LLM, which comes as text rather than a file.

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    ClipboardEvent, DataTransfer, DragEvent, File, FileSystemDirectoryEntry, FileSystemEntry,
    FileSystemFileEntry,
};

use super::Ui;

/// What *Files…* offers to pick: documents and annotation files.
pub(super) const ACCEPT: &str =
    ".html,.htm,text/html,.jsonld,.json,application/ld+json,application/json";

fn named(file: &File, endings: &[&str]) -> bool {
    let name = file.name().to_ascii_lowercase();
    endings.iter().any(|ending| name.ends_with(ending))
}

/// An HTML document, by its name or else its type.
fn is_document(file: &File) -> bool {
    named(file, &[".html", ".htm"]) || file.type_() == "text/html"
}

/// An annotations file: the W3C's JSON-LD, or JSON.
fn is_annotations(file: &File) -> bool {
    named(file, &[".jsonld", ".json"])
        || matches!(
            file.type_().as_str(),
            "application/ld+json" | "application/json"
        )
}

impl Ui {
    /// Take `files`, picked under *Files…* or dropped.
    pub(super) fn take_files(&self, files: Vec<File>) {
        let (annotations, rest): (Vec<File>, Vec<File>) =
            files.into_iter().partition(is_annotations);
        let ui = *self;
        spawn_local(async move {
            let mut texts = Vec::new();
            for file in &annotations {
                let text = JsFuture::from(file.text())
                    .await
                    .ok()
                    .and_then(|text| text.as_string());
                match text {
                    Some(text) => texts.push((file.name(), text)),
                    None => ui
                        .notice
                        .set(Some(format!("Could not read {}.", file.name()))),
                }
            }
            if !rest.iter().any(is_document) {
                if !texts.is_empty() && ui.reading.with_untracked(Option::is_some) {
                    // One step to undo, however many files.
                    let what = match texts.as_slice() {
                        [(name, _)] => format!("the import of {name}"),
                        several => format!("the import of {} files", several.len()),
                    };
                    ui.record(what, || {
                        for (name, text) in &texts {
                            ui.import_text(name, text);
                        }
                    });
                } else if let Some((name, _)) = texts.first() {
                    ui.notice.set(Some(format!(
                        "{name} holds annotations. Open the document they are about, \
                         or choose both at once."
                    )));
                } else if let Some(file) = rest.first() {
                    ui.notice.set(Some(format!(
                        "{} is neither an HTML document nor annotations.",
                        file.name()
                    )));
                }
                return;
            }
            ui.pending.set_value(texts);
            match <[File; 1]>::try_from(rest) {
                Ok([document]) => ui.open_file(document),
                Err(rest) => {
                    ui.open_folder(rest.into_iter().map(|file| (file.name(), file)).collect())
                }
            }
        });
    }

    /// Take a drop on the app or on the document, if it carries files: a
    /// folder, read whole, or files.
    /// Text pasted outside the app's fields and the document's: annotations
    /// for the document open, one step to undo.
    pub(super) fn paste(&self, ev: &ClipboardEvent) {
        if super::history::in_text_field(ev.target()) {
            return;
        }
        let Some(text) = ev
            .clipboard_data()
            .and_then(|data| data.get_data("text/plain").ok())
            .filter(|text| !text.trim().is_empty())
        else {
            return;
        };
        ev.prevent_default();
        if self.reading.with_untracked(Option::is_none) {
            self.notice.set(Some(
                "Open the document the pasted annotations are about first.".to_string(),
            ));
            return;
        }
        let ui = *self;
        self.record("the pasted annotations", || ui.pasted(&text));
    }

    pub(super) fn dropped(&self, ev: &DragEvent) {
        let Some(transfer) = ev.data_transfer().filter(carries_files) else {
            return;
        };
        ev.prevent_default();
        // Its entries can be read only while the drop lasts.
        let items = transfer.items();
        let folder = (0..items.length())
            .filter_map(|i| items.get(i))
            .filter_map(|item| item.webkit_get_as_entry().ok().flatten())
            .find(FileSystemEntry::is_directory);
        if let Some(folder) = folder {
            let ui = *self;
            spawn_local(async move {
                let files = files_in(folder.unchecked_ref()).await;
                ui.pending.set_value(Vec::new());
                ui.open_folder(files);
            });
            return;
        }
        let files = transfer
            .files()
            .map(|list| (0..list.length()).filter_map(|i| list.get(i)).collect())
            .unwrap_or_default();
        self.take_files(files);
    }
}

/// Let files be dropped over the app or the document, and nothing else:
/// text dragged into the editor is the editor's.
pub(super) fn allow_drop(ev: &DragEvent) {
    if ev
        .data_transfer()
        .is_some_and(|transfer| carries_files(&transfer))
    {
        ev.prevent_default();
    }
}

fn carries_files(transfer: &DataTransfer) -> bool {
    transfer
        .types()
        .iter()
        .any(|kind| kind.as_string().as_deref() == Some("Files"))
}

/// Every file in `folder`, a dropped folder, with its path inside it.
///
/// Drops hand over entries of the file system rather than files with their
/// paths, as the folder picker does; their API takes callbacks, and gives a
/// folder's entries in batches until an empty one.
pub async fn files_in(folder: &FileSystemDirectoryEntry) -> Vec<(String, File)> {
    let root = format!("{}/", folder.full_path());
    let mut files = Vec::new();
    let mut folders = vec![folder.clone()];
    while let Some(folder) = folders.pop() {
        let reader = folder.create_reader();
        loop {
            let batch = called_back(|resolve, reject| {
                if reader
                    .read_entries_with_callback_and_callback(resolve, reject)
                    .is_err()
                {
                    let _ = reject.call0(&JsValue::NULL);
                }
            })
            .await;
            let entries: Vec<FileSystemEntry> = batch
                .map(|batch| {
                    js_sys::Array::from(&batch)
                        .iter()
                        .map(JsCast::unchecked_into)
                        .collect()
                })
                .unwrap_or_default();
            if entries.is_empty() {
                break;
            }
            for entry in entries {
                if entry.is_directory() {
                    folders.push(entry.unchecked_into());
                    continue;
                }
                let file = called_back(|resolve, reject| {
                    entry
                        .unchecked_ref::<FileSystemFileEntry>()
                        .file_with_callback_and_callback(resolve, reject);
                })
                .await;
                if let Some(file) = file {
                    let path = entry.full_path();
                    let path = path
                        .strip_prefix(&root)
                        .map_or_else(|| entry.name(), str::to_string);
                    files.push((path, file.unchecked_into()));
                }
            }
        }
    }
    files
}

/// What a call of the file system API hands its success callback, or `None`
/// if it calls its error callback.
async fn called_back(call: impl FnOnce(&js_sys::Function, &js_sys::Function)) -> Option<JsValue> {
    let mut call = Some(call);
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        if let Some(call) = call.take() {
            call(&resolve, &reject);
        }
    });
    JsFuture::from(promise).await.ok()
}
