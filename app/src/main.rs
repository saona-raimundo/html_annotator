//! HTML annotator: annotate HTML documents the way one annotates PDFs.
//!
//! Open a local HTML file, select text to comment on it, and export the
//! annotations as W3C Web Annotations or Markdown. The document never leaves
//! the browser. Everything is in the library; this only starts it.

#![forbid(unsafe_code)]

fn main() {
    html_annotator_app::ui::start();
}
