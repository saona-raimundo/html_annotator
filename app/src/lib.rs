//! HTML annotator in the browser: the DOM layer and the interface.
//!
//! Everything that touches the rendered document is in [`dom`]; the
//! interface built on it is [`ui`]. Both are a library rather than modules of
//! the binary so that `tests/` can run them in a real browser with
//! wasm-bindgen-test. The binary only starts the interface.

#![forbid(unsafe_code)]

pub mod dom;
pub mod ui;
