//! The DOM layer of HTML annotator.
//!
//! Everything that touches the rendered document is in [`dom`]. It is a
//! library, rather than a module of the binary, so that `tests/dom.rs` can run
//! it in a real browser with wasm-bindgen-test. The interface is `main.rs`.

#![forbid(unsafe_code)]

pub mod dom;
