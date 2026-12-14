//! Lists the fixture corpus for `tests/fixtures.rs`.
//!
//! Every directory under `../tests` with an `expected.json` is a fixture
//! family, and every `*.html` in its `producers/` is one rendering of it. The
//! list is generated with an `include_str!` of each file, because WebAssembly
//! in a browser cannot read the files itself; and generated rather than
//! written out, so that adding a rendering or a whole family needs no change
//! to the test, as in pdf_annotation_extractor.
//!
//! Only `tests/fixtures.rs` includes the list. The app never does, so the
//! corpus does not reach the bundle.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests");
    println!("cargo:rerun-if-changed={}", tests.display());

    let mut families: Vec<(String, PathBuf, Vec<PathBuf>)> = Vec::new();
    for dir in sorted(&tests) {
        let expected = dir.join("expected.json");
        if !expected.is_file() {
            continue;
        }
        let producers: Vec<PathBuf> = sorted(&dir.join("producers"))
            .into_iter()
            .filter(|path| path.extension().is_some_and(|e| e == "html"))
            .collect();
        assert!(
            !producers.is_empty(),
            "fixture family {} has expected.json but no producers/*.html",
            dir.display()
        );
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        families.push((name, expected, producers));
    }

    let path = |p: &Path| p.canonicalize().unwrap().display().to_string();
    let mut out = String::from("const FAMILIES: &[Family] = &[\n");
    for (name, expected, producers) in &families {
        writeln!(
            out,
            "    Family {{ name: {name:?}, expected: include_str!({:?}), producers: &[",
            path(expected)
        )
        .unwrap();
        for producer in producers {
            let file = producer.file_name().unwrap().to_string_lossy();
            writeln!(
                out,
                "        ({file:?}, include_str!({:?})),",
                path(producer)
            )
            .unwrap();
        }
        out.push_str("    ] },\n");
    }
    out.push_str("];\n");

    let generated = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("fixtures.rs");
    std::fs::write(&generated, out).unwrap();
}

/// The entries of `dir`, sorted; none if it does not exist.
fn sorted(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    entries.sort();
    entries
}
