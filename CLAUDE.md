# HTML annotator

Instructions for Claude working in this repository. The design is in
[Specification and plan.md](Specification%20and%20plan.md), the app's
decisions in [app/README.md](app/README.md), and how to build and test in
[README.md](README.md#development).

## Check every feature proposal against the W3C specifications

Annotations are stored, imported and exported in the W3C Web Annotation
Data Model, with no model of the tool's own behind it: the specification's
hard constraint *Native W3C model*. So before a feature is designed, let
alone built, check that the W3C specifications can carry it, and tell the
user whether they can, citing the section that does:

- [Web Annotation Data Model](https://www.w3.org/TR/annotation-model/), the
  W3C Recommendation of 2017: what an annotation, its bodies and targets can
  say.
- [Web Annotation Vocabulary](https://www.w3.org/TR/annotation-vocab/): the
  terms and their meaning.
- [Selectors and States](https://www.w3.org/TR/selectors-states/), a W3C
  Note: the selectors and states on their own.
- The Web Annotation Protocol is for servers, and this tool has none.

How:

1. Find the construct the feature maps onto: a motivation, a body and its
   purpose, a selector, a state, a style, an agent's properties, a
   collection's.
2. Read its MUSTs and SHOULDs, and check them against the W3C's own
   conformance schemas, vendored in `tests/w3c/annotation-tests/`
   (`annotations/annotationMusts.test`, `annotationOptionals.test` and the
   schemas they list). The Recommendation's examples are in
   `tests/w3c/anno*.json`.
3. Build the feature as that construct, and add what it writes to
   `tests/schemas.rs`, which validates every file the core writes.
4. If the specifications cannot carry the feature, say so before building
   anything, and propose the nearest construct that can, or a departure
   that is explicit and documented, as `target.source` of a local file is
   (see *Decisions that were open* in the specification).

For example, colours: the Data Model's §4.4 *Styles* gives an annotation
its own `stylesheet`, an embedded `CssStylesheet`, and its targets a
`styleClass` naming a rule of it; the suite's `4.4-styleClassValidIfPresent`
requires the stylesheet wherever a class is used.

## Every feature and bug fix comes with a test

A test that fails without the change. Break the change on purpose and see
the test fail before calling the work done.
