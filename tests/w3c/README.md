# W3C example annotations

The example annotations of the Web Annotation Data Model, used by
`tests/w3c.rs` to check that every one of them survives a round trip through
this crate's model types.

- Source: <https://github.com/w3c/web-annotation/tree/gh-pages/model/wd2/examples/correct>,
  the repository the Recommendation was published from, at commit
  `46de385ecb84c831c2595f02c7326325254b583a` (the last change to that folder,
  2016-11-12). `anno1.json` to `anno43.json` and `collection1.json`, which holds
  all 43 as the items of one page.
- Original document: [Web Annotation Data Model](https://www.w3.org/TR/annotation-model/),
  W3C Recommendation, 23 February 2017.
- Copyright © 2017 [W3C](https://www.w3.org/)® ([MIT](https://www.csail.mit.edu/),
  [ERCIM](https://www.ercim.eu/), [Keio](https://www.keio.ac.jp/),
  [Beihang](http://ev.buaa.edu.cn/)). Licensed under the
  [W3C Document License](https://www.w3.org/Consortium/Legal/copyright-documents).

The files are copied unmodified. Do not edit them: a test that fails on one of
them is a gap in the model, not in the example.
