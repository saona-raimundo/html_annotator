//! A document's resources, found in the folder it came in.
//!
//! A Quarto report rendered without `embed-resources` is a folder: the HTML
//! and, beside it, `report_files/` with its stylesheets, scripts, fonts and
//! figures. Picked alone, the HTML shows without them, since a frame has no
//! way to reach its neighbours on disk. Opened as a folder, each relative
//! reference the document makes is resolved to a file of the folder, which
//! the app then hands the frame as a `blob:` URL, and so is each reference
//! its stylesheets make. These are the string operations that takes, which
//! need no browser.
//!
//! Paths are relative to the folder's root, with `/` between names, as
//! `webkitRelativePath` gives them once the folder's own name is taken off.

/// The file of the folder that `reference` names from the file at `from`,
/// and what to keep after its URL: the fragment, `#…`, or nothing.
///
/// `None` for what is not a file of the folder: an absolute URL (`data:` and
/// `blob:` included), a reference to the document itself (empty, or only a
/// fragment), and a path that climbs above the folder's root. A query is
/// dropped, since a file has none. A root-relative path starts at the
/// folder's root, which is the site's when the folder is a saved site.
/// Percent-escapes are decoded, as a server would before finding the file.
pub fn resolve(from: &str, reference: &str) -> Option<(String, String)> {
    // Browsers read a backslash in a path as a slash.
    let reference = reference.trim().replace('\\', "/");
    let (rest, fragment) = match reference.find('#') {
        Some(at) => (&reference[..at], &reference[at..]),
        None => (reference.as_str(), ""),
    };
    let rest = rest.split('?').next().unwrap_or_default();
    if rest.is_empty() || rest.starts_with("//") || has_scheme(rest) {
        return None;
    }
    let mut segments: Vec<&str> = Vec::new();
    if !rest.starts_with('/') {
        segments.extend(from.split('/'));
        // The directory `from` is in.
        segments.pop();
    }
    for segment in rest.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            name => segments.push(name),
        }
    }
    let path = percent_decoded(&segments.join("/"))?;
    (!path.is_empty()).then(|| (path, fragment.to_string()))
}

/// Whether `reference` begins with a URL scheme, `https:` or `data:`.
fn has_scheme(reference: &str) -> bool {
    let Some((scheme, _)) = reference.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// `%XX` escapes decoded; `None` when the bytes are not UTF-8. A `%` that
/// begins no escape stays, as it does in a browser.
fn percent_decoded(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escape = (bytes[i] == b'%')
            .then(|| bytes.get(i + 1..i + 3))
            .flatten()
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escape {
            Some(byte) => {
                decoded.push(byte);
                i += 3;
            }
            None => {
                decoded.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8(decoded).ok()
}

/// `css` with the URL of every `url(…)` and every `@import "…"` replaced by
/// what `rewrite` returns for it, or left as it was where that is `None`.
///
/// Comments and every other string are skipped, so that
/// `content: "url(x)"` stays as it is. A rewritten URL is written quoted;
/// a `blob:` URL needs no escaping between double quotes.
pub fn rewrite_css(css: &str, mut rewrite: impl FnMut(&str) -> Option<String>) -> String {
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    // `css[copied..]` is still to be copied into `out`.
    let mut copied = 0;
    let mut replace = |out: &mut String, from: usize, to: usize, url: &str, call: bool| {
        out.push_str(&css[copied..from]);
        if call {
            out.push_str("url(\"");
            out.push_str(url);
            out.push_str("\")");
        } else {
            out.push('"');
            out.push_str(url);
            out.push('"');
        }
        copied = to;
    };
    // Whether the last token was `@import`, whose string is a URL.
    let mut importing = false;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"/*") {
            i = find(bytes, b"*/", i + 2).map_or(bytes.len(), |end| end + 2);
            continue;
        }
        match bytes[i] {
            quote @ (b'"' | b'\'') => {
                let end = string_end(bytes, i + 1, quote);
                // Not a let chain: they came after the core's rust-version.
                if importing && bytes.get(end) == Some(&quote) {
                    if let Some(url) = rewrite(&css[i + 1..end]) {
                        replace(&mut out, i, end + 1, &url, false);
                    }
                }
                importing = false;
                i = end + 1;
            }
            b'@' if starts_with_ignoring_case(&bytes[i..], b"@import") => {
                importing = true;
                i += b"@import".len();
            }
            b'u' | b'U'
                if starts_with_ignoring_case(&bytes[i..], b"url(")
                    && !i
                        .checked_sub(1)
                        .is_some_and(|before| is_name(bytes[before])) =>
            {
                importing = false;
                let Some((start, end, close)) = url_argument(bytes, i + b"url(".len()) else {
                    i += b"url(".len();
                    continue;
                };
                if let Some(url) = rewrite(&css[start..end]) {
                    replace(&mut out, i, close + 1, &url, true);
                }
                i = close + 1;
            }
            byte if byte.is_ascii_whitespace() => i += 1,
            _ => {
                importing = false;
                i += 1;
            }
        }
    }
    out.push_str(&css[copied..]);
    out
}

/// Where the URL inside `url(` begins and ends, and where its `)` is, for
/// the argument starting at `from`: quoted or not, with whitespace around.
fn url_argument(bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
    let skip = |mut at: usize| {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        at
    };
    let start = skip(from);
    match *bytes.get(start)? {
        quote @ (b'"' | b'\'') => {
            let end = string_end(bytes, start + 1, quote);
            let close = skip(end + 1);
            (bytes.get(close) == Some(&b')')).then_some((start + 1, end, close))
        }
        _ => {
            let close = find(bytes, b")", start)?;
            let mut end = close;
            while end > start && bytes[end - 1].is_ascii_whitespace() {
                end -= 1;
            }
            Some((start, end, close))
        }
    }
}

/// Where the string that began before `from` ends: its closing quote, or
/// the end of the line or of the text for one left open.
fn string_end(bytes: &[u8], from: usize, quote: u8) -> usize {
    let mut at = from;
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'\\' => at += 2,
            b'\n' => return at,
            _ if byte == quote => return at,
            _ => at += 1,
        }
    }
    bytes.len()
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    haystack
        .get(from..)?
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|at| from + at)
}

fn starts_with_ignoring_case(bytes: &[u8], prefix: &[u8]) -> bool {
    bytes
        .get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
}

/// A byte that continues a CSS name: `myurl(` is not `url(`.
fn is_name(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_') || byte >= 0x80
}

/// `srcset` with the URL of every candidate replaced by what `rewrite`
/// returns for it, its width or density kept.
pub fn rewrite_srcset(srcset: &str, mut rewrite: impl FnMut(&str) -> Option<String>) -> String {
    let mut candidates = Vec::new();
    let mut rest = srcset;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
        if rest.is_empty() {
            break;
        }
        let url_end = rest
            .find(|c: char| c.is_ascii_whitespace())
            .unwrap_or(rest.len());
        let (mut url, mut descriptor) = (&rest[..url_end], "");
        rest = &rest[url_end..];
        // A URL that ends in a comma ends its candidate.
        if url.ends_with(',') {
            url = url.trim_end_matches(',');
        } else {
            let end = rest.find(',').unwrap_or(rest.len());
            descriptor = rest[..end].trim();
            rest = &rest[end..];
        }
        let url = rewrite(url).unwrap_or_else(|| url.to_string());
        candidates.push(if descriptor.is_empty() {
            url
        } else {
            format!("{url} {descriptor}")
        });
    }
    candidates.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolved(from: &str, reference: &str) -> Option<String> {
        resolve(from, reference).map(|(path, fragment)| path + &fragment)
    }

    #[test]
    fn a_reference_resolves_beside_the_file_it_is_in() {
        assert_eq!(
            resolved("report.html", "report_files/libs/style.css").as_deref(),
            Some("report_files/libs/style.css")
        );
        assert_eq!(
            resolved("posts/one.html", "../images/a.png").as_deref(),
            Some("images/a.png")
        );
        assert_eq!(
            resolved("posts/one.html", "./figure.svg").as_deref(),
            Some("posts/figure.svg")
        );
        // Root-relative: from the folder's root.
        assert_eq!(
            resolved("posts/one.html", "/site_libs/x.js").as_deref(),
            Some("site_libs/x.js")
        );
    }

    #[test]
    fn queries_go_and_fragments_stay() {
        assert_eq!(
            resolve("a.html", "icons.svg?v=2#arrow"),
            Some(("icons.svg".to_string(), "#arrow".to_string()))
        );
    }

    #[test]
    fn escapes_are_decoded_and_backslashes_are_slashes() {
        assert_eq!(
            resolved("a.html", "my%20figure%C3%A9.png").as_deref(),
            Some("my figureé.png")
        );
        assert_eq!(
            resolved("a.html", "dir\\b.png").as_deref(),
            Some("dir/b.png")
        );
        // A % that begins no escape is a %.
        assert_eq!(resolved("a.html", "100%.png").as_deref(), Some("100%.png"));
    }

    #[test]
    fn what_is_not_a_file_of_the_folder_is_left_alone() {
        for reference in [
            "https://example.org/a.css",
            "//cdn.example.org/a.js",
            "data:image/png;base64,AAAA",
            "blob:https://example.org/1234",
            "mailto:someone@example.org",
            "#section",
            "",
            "   ",
            "../outside.css",
            "a/../../outside.css",
        ] {
            assert_eq!(resolve("index.html", reference), None, "{reference}");
        }
    }

    fn marked(reference: &str) -> Option<String> {
        Some(format!("blob:{reference}"))
    }

    #[test]
    fn every_url_of_a_stylesheet_is_rewritten() {
        let css = r#"@import "base.css";
@import url(theme.css) screen;
@font-face { src: url('fonts/a.woff2') format("woff2"), url( fonts/a.woff ) }
p { background: URL("dot.png") no-repeat }"#;
        assert_eq!(
            rewrite_css(css, marked),
            r#"@import "blob:base.css";
@import url("blob:theme.css") screen;
@font-face { src: url("blob:fonts/a.woff2") format("woff2"), url("blob:fonts/a.woff") }
p { background: url("blob:dot.png") no-repeat }"#
        );
    }

    #[test]
    fn strings_comments_and_other_functions_are_left_alone() {
        let css = r#"/* url(old.png) */ q::before { content: "url(x)" } .a { mask: myurl(y) }"#;
        assert_eq!(rewrite_css(css, marked), css);
        // A format() string after a url() is not an import.
        let css = r#"@font-face { src: url(a.woff) format("woff") }"#;
        assert_eq!(
            rewrite_css(css, marked),
            r#"@font-face { src: url("blob:a.woff") format("woff") }"#
        );
    }

    #[test]
    fn a_url_the_rewrite_declines_stays_as_written() {
        let css = "a { b: url( https://example.org/x.png ) } c { d: url(y.png) }";
        let kept = rewrite_css(css, |url| {
            (!url.starts_with("https:")).then(|| format!("blob:{url}"))
        });
        assert_eq!(
            kept,
            "a { b: url( https://example.org/x.png ) } c { d: url(\"blob:y.png\") }"
        );
    }

    #[test]
    fn broken_css_is_copied_rather_than_lost() {
        for css in [
            "p { background: url(",
            "@import \"unclosed",
            "a { content: 'x",
            "é url(ü.png) ü",
        ] {
            let out = rewrite_css(css, marked);
            assert!(out.len() >= css.len(), "{css:?} became {out:?}");
        }
        assert_eq!(
            rewrite_css("é url(ü.png) ü", marked),
            "é url(\"blob:ü.png\") ü"
        );
    }

    #[test]
    fn every_candidate_of_a_srcset_is_rewritten() {
        assert_eq!(
            rewrite_srcset("a.png 1x, b.png 2x", marked),
            "blob:a.png 1x, blob:b.png 2x"
        );
        assert_eq!(
            rewrite_srcset("  small.jpg 480w,large.jpg   1080w ", marked),
            "blob:small.jpg 480w, blob:large.jpg 1080w"
        );
        assert_eq!(rewrite_srcset("only.png", marked), "blob:only.png");
        assert_eq!(
            rewrite_srcset("a.png, b.png 2x", marked),
            "blob:a.png, blob:b.png 2x"
        );
        // As the HTML specification reads it: a comma needs whitespace after
        // it to end a URL that does not end there, since `data:` URLs hold
        // commas.
        assert_eq!(
            rewrite_srcset("a.png,b.png 2x", marked),
            "blob:a.png,b.png 2x"
        );
    }
}
