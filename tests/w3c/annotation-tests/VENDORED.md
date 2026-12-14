# W3C Web Annotation tests

The conformance tests of the Web Annotation Data Model, written by the W3C
Web Annotation Working Group as JSON Schemas: one schema per requirement of
the model (`annotations/`, `collections/`), the shared definitions they refer
to (`definitions/`), and `.test` files grouping them into the MUSTs and the
optional features. `tests/schemas.rs` validates every file this crate writes
against all of them.

- Source: <https://github.com/w3c/web-annotation-tests>, at the commit in
  `COMMIT` (2019-03-05). Only `README.md`, `license.md` and the `.json` and
  `.test` files under `annotations/`, `collections/` and `definitions/` were
  copied; they are unmodified.
- Licence: dual-licensed under the W3C Test Suite Licence and the W3C 3-clause
  BSD Licence, as `license.md` says; see
  <http://www.w3.org/Consortium/Legal/2008/04-testsuite-copyright.html>.

Do not edit these files. A test that fails against one of them is a gap in
this crate or in the harness, not in the schema.
