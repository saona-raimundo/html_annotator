//! A formula's MathML: for quoting part of a formula, and for writing that
//! part as TeX.
//!
//! The app reads it from the DOM with the projection: every element of the
//! MathML whose text the projection holds, and where that text lies. Two
//! things come of it. A selection inside one formula quotes that part of it,
//! by whole tokens ([`Node::snap`]), where a formula without MathML is taken
//! whole. And the Markdown export, which writes a whole formula as the TeX
//! its page carries, writes a part of one as TeX made from its MathML
//! ([`tex`]): no page says which TeX a part of a formula was written as. A
//! whole formula whose page carries no TeX is written the same way.
//!
//! The TeX is made, not recovered, so it is spelt as the MathML says rather
//! than as the author typed: `X_{i}` for `X_i`, and `\mathbf{1}` for the bold
//! digit one that Pandoc writes for it. A symbol with no TeX name here stays
//! the character it is, which MathJax and KaTeX read as that symbol.

use crate::projection::{Projection, Span};

/// An element of a formula's MathML.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// Its local name: `mi`, `msub`, `mfrac` and so on.
    pub name: String,
    /// Where its text lies in the projection. An element without text, such
    /// as `<mspace>`, has an empty span where it stands.
    pub span: Span,
    /// Those of [`ATTRIBUTES`] it has, with their values.
    pub attributes: Vec<(String, String)>,
    pub children: Vec<Node>,
}

/// The attributes that change how an element is written as TeX: the only
/// ones the app needs to read.
pub const ATTRIBUTES: &[&str] = &[
    "close",
    "linethickness",
    "mathvariant",
    "notation",
    "open",
    "separators",
    "width",
];

/// The elements whose text is one unit of a formula: an identifier, a
/// number, an operator, text. A selection never cuts one.
const TOKENS: &[&str] = &["mi", "mn", "mo", "mtext", "ms"];

/// Names TeX has a command for, which MathML sets as one token: `sin`.
const FUNCTIONS: &[&str] = &[
    "arccos", "arcsin", "arctan", "arg", "cos", "cosh", "cot", "coth", "csc", "deg", "det", "dim",
    "exp", "gcd", "hom", "inf", "ker", "lg", "lim", "liminf", "limsup", "ln", "log", "max", "min",
    "Pr", "sec", "sin", "sinh", "sup", "tan", "tanh",
];

/// Those of [`FUNCTIONS`] that take their limits below them, as `\lim`.
const LIMITS: &[&str] = &[
    "det", "gcd", "inf", "lim", "liminf", "limsup", "max", "min", "Pr", "sup",
];

/// Operators that take their limits below and above them, as `\sum`.
const LARGE: &[char] = &[
    '∑', '∏', '∐', '∫', '∬', '∭', '∮', '⋃', '⋂', '⨁', '⨂', '⨀', '⋁', '⋀', '⨄', '⨆',
];

impl Node {
    /// `span`, which lies inside this formula, as a selection quotes it: by
    /// whole tokens, never half of `sin` or of a number. An end inside a
    /// token moves out to the token's edge; one in the space between tokens,
    /// which shows nothing, to the nearest token inside the span. A span
    /// that takes every token takes the whole formula, and one that takes
    /// none is empty.
    pub fn snap(&self, span: Span) -> Span {
        let tokens = self.tokens();
        let (Some(first), Some(last)) = (tokens.first(), tokens.last()) else {
            return self.span;
        };
        let start = tokens
            .iter()
            .find(|token| token.end > span.start)
            .map_or(span.end, |token| token.start);
        let end = tokens
            .iter()
            .rev()
            .find(|token| token.start < span.end)
            .map_or(span.start, |token| token.end);
        if start <= first.start && end >= last.end {
            return self.span;
        }
        Span::new(start, end.max(start))
    }

    /// The spans of its tokens with text, in document order.
    fn tokens(&self) -> Vec<Span> {
        let mut tokens = Vec::new();
        let mut stack = vec![self];
        while let Some(node) = stack.pop() {
            if node.is_token() {
                if !node.span.is_empty() {
                    tokens.push(node.span);
                }
            } else {
                stack.extend(node.children.iter().rev());
            }
        }
        tokens
    }

    fn is_token(&self) -> bool {
        TOKENS.contains(&self.name.as_str())
    }

    fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// `part` of the formula `node` as TeX, on one line: all of it as its
/// elements say, or else the elements `part` covers, one after the other,
/// and a token it covers in part as far as it covers it.
pub fn tex(node: &Node, projection: &Projection, part: Span) -> String {
    let mut out = String::new();
    write(node, projection, part, &mut out);
    out
}

fn write(node: &Node, projection: &Projection, part: Span, out: &mut String) {
    if node.span.is_empty() {
        // An element without text, a space: kept between covered ones.
        if part.start < node.span.start && node.span.start < part.end {
            whole(node, projection, out);
        }
    } else if part.start <= node.span.start && node.span.end <= part.end {
        whole(node, projection, out);
    } else if node.span.overlaps(part) {
        if node.is_token() {
            let covered = Span::new(node.span.start.max(part.start), node.span.end.min(part.end));
            token(node, projection.get(covered).unwrap_or(""), out);
        } else {
            for child in &node.children {
                write(child, projection, part, out);
            }
        }
    }
}

/// All of `node` as TeX, appended to `out`.
fn whole(node: &Node, projection: &Projection, out: &mut String) {
    let children = &node.children;
    let child = |i: usize| {
        children
            .get(i)
            .map_or_else(String::new, |child| tex_of(child, projection))
    };
    match node.name.as_str() {
        "mi" | "mn" | "mo" | "mtext" | "ms" => {
            token(node, projection.get(node.span).unwrap_or(""), out);
        }
        "msub" => scripts(
            out,
            base(children.first(), projection),
            Some(child(1)),
            None,
        ),
        "msup" => match children.get(1).map(|sup| primes(sup, projection)) {
            // f′ is f' in TeX, which sets the prime as a superscript itself.
            Some(primes) if primes > 0 => {
                let base = base(children.first(), projection);
                push(out, &format!("{base}{}", "'".repeat(primes)));
            }
            _ => scripts(
                out,
                base(children.first(), projection),
                None,
                Some(child(1)),
            ),
        },
        "msubsup" => scripts(
            out,
            base(children.first(), projection),
            Some(child(1)),
            Some(child(2)),
        ),
        "munder" => under_over(node, projection, Some(1), None, out),
        "mover" => under_over(node, projection, None, Some(1), out),
        "munderover" => under_over(node, projection, Some(1), Some(2), out),
        "mfrac" => {
            let (numerator, denominator) = (child(0), child(1));
            if node.attribute("linethickness").is_some_and(is_zero) {
                push(out, &format!("{{{numerator} \\atop {denominator}}}"));
            } else {
                push(out, &format!("\\frac{{{numerator}}}{{{denominator}}}"));
            }
        }
        "msqrt" => push(out, &format!("\\sqrt{{{}}}", all(children, projection))),
        "mroot" => push(out, &format!("\\sqrt[{}]{{{}}}", child(1), child(0))),
        "mtable" => {
            let rows: Vec<String> = children
                .iter()
                .map(|row| {
                    // A labelled row's first cell is its label.
                    let cells = match row.name.as_str() {
                        "mlabeledtr" => row.children.get(1..).unwrap_or(&[]),
                        _ => &row.children[..],
                    };
                    cells
                        .iter()
                        .map(|cell| tex_of(cell, projection))
                        .collect::<Vec<_>>()
                        .join(" & ")
                })
                .collect();
            push(
                out,
                &format!("\\begin{{matrix}} {} \\end{{matrix}}", rows.join(" \\\\ ")),
            );
        }
        "menclose" => {
            let inner = all(children, projection);
            let notation = node.attribute("notation").unwrap_or("");
            let has = |name: &str| notation.split_whitespace().any(|n| n == name);
            if has("box") || has("roundedbox") {
                push(out, &format!("\\boxed{{{inner}}}"));
            } else if has("updiagonalstrike") {
                push(out, &format!("\\cancel{{{inner}}}"));
            } else {
                push(out, &inner);
            }
        }
        "mphantom" => push(out, &format!("\\phantom{{{}}}", all(children, projection))),
        "mspace" => push(out, space(node.attribute("width").unwrap_or(""))),
        "mfenced" => {
            let separators: Vec<char> = node
                .attribute("separators")
                .unwrap_or(",")
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            let mut fenced = symbols(node.attribute("open").unwrap_or("("));
            for (i, child) in children.iter().enumerate() {
                if i > 0 {
                    let separator = separators.get(i - 1).or(separators.last());
                    if let Some(separator) = separator {
                        push(&mut fenced, &symbols(&separator.to_string()));
                    }
                }
                whole(child, projection, &mut fenced);
            }
            push(
                &mut fenced,
                &symbols(node.attribute("close").unwrap_or(")")),
            );
            push(out, &fenced);
        }
        // The first child is what shows: the rest are alternatives, or
        // other encodings of it.
        "maction" | "semantics" => {
            if let Some(first) = children.first() {
                whole(first, projection, out);
            }
        }
        // An element the app did not read into: its text as it is.
        _ if children.is_empty() => {
            push(out, &symbols(projection.get(node.span).unwrap_or("")));
        }
        // `math`, `mrow`, `mstyle`, `mpadded` and the like: their children.
        _ => {
            for child in children {
                whole(child, projection, out);
            }
        }
    }
}

fn tex_of(node: &Node, projection: &Projection) -> String {
    let mut out = String::new();
    whole(node, projection, &mut out);
    out
}

fn all(nodes: &[Node], projection: &Projection) -> String {
    let mut out = String::new();
    for node in nodes {
        whole(node, projection, &mut out);
    }
    out
}

/// The base of scripts: in braces, unless TeX takes it as one unit.
fn base(node: Option<&Node>, projection: &Projection) -> String {
    let tex = node.map_or_else(String::new, |node| tex_of(node, projection));
    if atom(&tex) {
        tex
    } else {
        format!("{{{tex}}}")
    }
}

fn scripts(out: &mut String, base: String, sub: Option<String>, sup: Option<String>) {
    let mut tex = base;
    if let Some(sub) = sub {
        tex.push_str(&format!("_{{{sub}}}"));
    }
    if let Some(sup) = sup {
        tex.push_str(&format!("^{{{sup}}}"));
    }
    push(out, &tex);
}

/// `munder`, `mover` or `munderover`, whose children `under` and `over` are
/// set below and above the first.
fn under_over(
    node: &Node,
    projection: &Projection,
    under: Option<usize>,
    over: Option<usize>,
    out: &mut String,
) {
    let children = &node.children;
    let Some(first) = children.first() else {
        return;
    };
    let text = |i: usize| {
        children
            .get(i)
            .filter(|child| child.is_token())
            .and_then(|child| projection.get(child.span))
            .map(str::trim)
    };
    // An accent: \hat{p}, \underline{x}. Narrow over one character, wide
    // over more, as \widehat{AB}.
    let accent = match (under, over) {
        (None, Some(i)) => text(i).and_then(accent_over),
        (Some(i), None) => text(i).and_then(accent_under),
        _ => None,
    };
    if let Some((narrow, wide)) = accent {
        let one = first.is_token()
            && projection
                .get(first.span)
                .is_some_and(|text| text.trim().chars().count() == 1);
        let command = if one { narrow } else { wide };
        push(
            out,
            &format!("\\{command}{{{}}}", tex_of(first, projection)),
        );
        return;
    }
    let tex_at = |i: usize| {
        children
            .get(i)
            .map_or_else(String::new, |child| tex_of(child, projection))
    };
    let (under, over) = (under.map(tex_at), over.map(tex_at));
    match limits(first, projection) {
        // \sum_{i=1}^{n}, \lim_{n \to \infty}: TeX sets these limits below
        // and above in display, as MathML does.
        Some(operator) => scripts(out, operator, under, over),
        None => {
            let mut tex = tex_of(first, projection);
            if let Some(under) = under {
                tex = format!("\\underset{{{under}}}{{{tex}}}");
            }
            if let Some(over) = over {
                tex = format!("\\overset{{{over}}}{{{tex}}}");
            }
            push(out, &tex);
        }
    }
}

/// The TeX of an operator that takes limits below and above it, if `node`
/// is one: a large operator, a function such as `lim`, or another name
/// MathML sets as an operator.
fn limits(node: &Node, projection: &Projection) -> Option<String> {
    if !node.is_token() {
        return None;
    }
    let text = projection.get(node.span)?.trim();
    let name: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut chars = name.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if LARGE.contains(&c) => symbol(c),
        (Some(_), Some(_)) if LIMITS.contains(&name.as_str()) => Some(format!("\\{name}")),
        (Some(_), Some(_))
            if node.name == "mo" && name.chars().all(|c| c.is_ascii_alphabetic()) =>
        {
            Some(format!("\\operatorname*{{{name}}}"))
        }
        _ => None,
    }
}

/// The TeX accents for a character set over a base: the command for a
/// base of one character, and the one for wider bases.
fn accent_over(text: &str) -> Option<(&'static str, &'static str)> {
    let mut chars = text.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return None;
    };
    Some(match c {
        '\u{0302}' | '^' | '\u{02C6}' => ("hat", "widehat"),
        '\u{0303}' | '~' | '\u{02DC}' => ("tilde", "widetilde"),
        '\u{0304}' | '\u{0305}' | '\u{00AF}' | '\u{203E}' => ("bar", "overline"),
        '\u{20D7}' | '\u{2192}' => ("vec", "overrightarrow"),
        '\u{20D6}' | '\u{2190}' => ("overleftarrow", "overleftarrow"),
        '\u{20E1}' | '\u{2194}' => ("overleftrightarrow", "overleftrightarrow"),
        '\u{0307}' | '\u{02D9}' => ("dot", "dot"),
        '\u{0308}' | '\u{00A8}' => ("ddot", "ddot"),
        '\u{20DB}' => ("dddot", "dddot"),
        '\u{030C}' | '\u{02C7}' => ("check", "check"),
        '\u{0306}' | '\u{02D8}' => ("breve", "breve"),
        '\u{0301}' | '\u{00B4}' => ("acute", "acute"),
        '\u{0300}' | '`' => ("grave", "grave"),
        '\u{030A}' | '\u{02DA}' => ("mathring", "mathring"),
        '\u{23DE}' | '\u{FE37}' => ("overbrace", "overbrace"),
        _ => return None,
    })
}

/// As [`accent_over`], for a character set under a base.
fn accent_under(text: &str) -> Option<(&'static str, &'static str)> {
    let mut chars = text.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return None;
    };
    Some(match c {
        '\u{0332}' | '\u{0331}' | '_' | '\u{00AF}' | '\u{203E}' => ("underline", "underline"),
        '\u{23DF}' | '\u{FE38}' => ("underbrace", "underbrace"),
        _ => return None,
    })
}

/// How many primes `node` is, if it is nothing but primes.
fn primes(node: &Node, projection: &Projection) -> usize {
    if !node.is_token() {
        return 0;
    }
    let text = projection.get(node.span).unwrap_or("").trim();
    let mut count = 0;
    for c in text.chars() {
        count += match c {
            '\'' | '′' => 1,
            '″' => 2,
            '‴' => 3,
            '⁗' => 4,
            _ => return 0,
        };
    }
    count
}

/// A token's text, all of it or the part covered, as TeX.
fn token(node: &Node, text: &str, out: &mut String) {
    match node.name.as_str() {
        "mtext" => push(out, &format!("\\text{{{}}}", text_mode(text))),
        "ms" => push(out, &format!("\\text{{\"{}\"}}", text_mode(text))),
        name => {
            let visible: String = text.trim().chars().filter(|&c| !invisible(c)).collect();
            if visible.is_empty() {
                return;
            }
            let variant = node.attribute("mathvariant");
            let word: String = visible.chars().filter(|c| !c.is_whitespace()).collect();
            let tex = if word.chars().count() > 1 && word.chars().all(|c| c.is_ascii_alphabetic()) {
                // A name, which MathML sets upright: sin, Var.
                if FUNCTIONS.contains(&word.as_str()) {
                    format!("\\{word}")
                } else if name == "mo" {
                    format!("\\operatorname{{{word}}}")
                } else {
                    styled(variant.unwrap_or("normal"), &word, true)
                }
            } else {
                let letters = visible.chars().all(|c| c.is_ascii_alphabetic());
                styled(variant.unwrap_or(""), &symbols(&visible), letters)
            };
            push(out, &tex);
        }
    }
}

/// `tex` in the style a `mathvariant` names. Upright, `normal`, is only
/// marked on Latin letters: TeX sets digits and capital Greek upright
/// anyway.
fn styled(variant: &str, tex: &str, letters: bool) -> String {
    let commands: &[&str] = match variant {
        "normal" if letters => &["mathrm"],
        "bold" => &["mathbf"],
        "bold-italic" => &["boldsymbol"],
        "double-struck" => &["mathbb"],
        "script" => &["mathcal"],
        "bold-script" => &["boldsymbol", "mathcal"],
        "fraktur" => &["mathfrak"],
        "bold-fraktur" => &["boldsymbol", "mathfrak"],
        "sans-serif" | "sans-serif-italic" => &["mathsf"],
        "bold-sans-serif" | "sans-serif-bold-italic" => &["boldsymbol", "mathsf"],
        "monospace" => &["mathtt"],
        _ => &[],
    };
    wrap(commands, tex)
}

/// `tex` inside each of `commands`, the first outermost.
fn wrap(commands: &[&str], tex: &str) -> String {
    commands
        .iter()
        .rev()
        .fold(tex.to_string(), |inner, command| {
            format!("\\{command}{{{inner}}}")
        })
}

/// Each character of `text` as TeX.
fn symbols(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().filter(|&c| !invisible(c)) {
        match symbol(c) {
            Some(tex) => push(&mut out, &tex),
            None => push(&mut out, c.encode_utf8(&mut [0; 4])),
        }
    }
    out
}

/// Text for `\text{…}`, with what TeX reads as markup there escaped.
fn text_mode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\textbackslash{}"),
            '{' | '}' | '$' | '%' | '#' | '&' | '_' => {
                out.push('\\');
                out.push(c);
            }
            '^' => out.push_str("\\^{}"),
            '~' => out.push_str("\\~{}"),
            _ => out.push(c),
        }
    }
    out
}

/// Operators that show nothing: function application, invisible times,
/// separator and plus, and zero-width spaces.
fn invisible(c: char) -> bool {
    matches!(c, '\u{2061}'..='\u{2064}' | '\u{200B}' | '\u{FEFF}')
}

/// Whether TeX takes `tex` as one unit, which a script may follow without
/// braces: one character, a control sequence, or a control word with one
/// argument in braces that holds none of its own, as `\hat{p}`.
fn atom(tex: &str) -> bool {
    let Some(rest) = tex.strip_prefix('\\') else {
        return tex.chars().count() == 1;
    };
    let name = rest.len()
        - rest
            .trim_start_matches(|c: char| c.is_ascii_alphabetic())
            .len();
    if name == 0 {
        return rest.chars().count() == 1;
    }
    let argument = &rest[name..];
    argument.is_empty()
        || argument
            .strip_prefix('{')
            .and_then(|inner| inner.strip_suffix('}'))
            .is_some_and(|inner| !inner.contains(['{', '}']))
}

/// Append `tex` to `out`, with a space between where TeX would otherwise
/// read on through a control word: `\in` then `a` is `\in a`, not `\ina`.
fn push(out: &mut String, tex: &str) {
    if tex.starts_with(|c: char| c.is_ascii_alphabetic()) && ends_in_control_word(out) {
        out.push(' ');
    }
    out.push_str(tex);
}

fn ends_in_control_word(tex: &str) -> bool {
    let name = tex.len()
        - tex
            .trim_end_matches(|c: char| c.is_ascii_alphabetic())
            .len();
    let before = &tex[..tex.len() - name];
    let slashes = before.len() - before.trim_end_matches('\\').len();
    // An even run of backslashes is line breaks, `\\`, and no command.
    name > 0 && slashes % 2 == 1
}

/// Whether a length is zero, as `linethickness="0"` makes a fraction
/// without a bar.
fn is_zero(length: &str) -> bool {
    let number = length
        .trim()
        .trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%');
    number.parse::<f64>().is_ok_and(|value| value == 0.0)
}

/// The TeX space nearest to `width`: an `em` length, or one of MathML's
/// named spaces.
fn space(width: &str) -> &'static str {
    let width = width.trim();
    let named = match width {
        "veryverythinmathspace" => Some(1.0 / 18.0),
        "verythinmathspace" => Some(2.0 / 18.0),
        "thinmathspace" => Some(3.0 / 18.0),
        "mediummathspace" => Some(4.0 / 18.0),
        "thickmathspace" => Some(5.0 / 18.0),
        "verythickmathspace" => Some(6.0 / 18.0),
        "veryverythickmathspace" => Some(7.0 / 18.0),
        _ => None,
    };
    let em = named.or_else(|| width.strip_suffix("em")?.trim().parse::<f64>().ok());
    match em {
        Some(em) if em < 0.0 => "\\!",
        Some(0.0) => "",
        Some(em) if em < 0.2 => "\\,",
        Some(em) if em < 0.25 => "\\:",
        Some(em) if em < 0.3 => "\\;",
        Some(em) if em < 0.75 => "\\ ",
        Some(em) if em < 1.5 => "\\quad",
        Some(_) => "\\qquad",
        None => "\\ ",
    }
}

/// A character as TeX writes it in math, when that is not the character
/// itself.
fn symbol(c: char) -> Option<String> {
    if let Some(tex) = alphanumeric(c) {
        return Some(tex);
    }
    let tex = match c {
        // What TeX reads as markup.
        '{' => "\\{",
        '}' => "\\}",
        '#' => "\\#",
        '$' => "\\$",
        '%' => "\\%",
        '&' => "\\&",
        '_' => "\\_",
        '\\' => "\\backslash",
        '~' => "\\sim",
        '^' => "\\hat{}",
        // Greek.
        'α' => "\\alpha",
        'β' => "\\beta",
        'γ' => "\\gamma",
        'δ' => "\\delta",
        'ε' => "\\varepsilon",
        'ϵ' => "\\epsilon",
        'ζ' => "\\zeta",
        'η' => "\\eta",
        'θ' => "\\theta",
        'ϑ' => "\\vartheta",
        'ι' => "\\iota",
        'κ' => "\\kappa",
        'ϰ' => "\\varkappa",
        'λ' => "\\lambda",
        'μ' => "\\mu",
        'ν' => "\\nu",
        'ξ' => "\\xi",
        'ο' => "o",
        'π' => "\\pi",
        'ϖ' => "\\varpi",
        'ρ' => "\\rho",
        'ϱ' => "\\varrho",
        'σ' => "\\sigma",
        'ς' => "\\varsigma",
        'τ' => "\\tau",
        'υ' => "\\upsilon",
        'φ' => "\\varphi",
        'ϕ' => "\\phi",
        'χ' => "\\chi",
        'ψ' => "\\psi",
        'ω' => "\\omega",
        'Γ' => "\\Gamma",
        'Δ' => "\\Delta",
        'Θ' | 'ϴ' => "\\Theta",
        'Λ' => "\\Lambda",
        'Ξ' => "\\Xi",
        'Π' => "\\Pi",
        'Σ' => "\\Sigma",
        'Υ' => "\\Upsilon",
        'Φ' => "\\Phi",
        'Ψ' => "\\Psi",
        'Ω' => "\\Omega",
        'Α' => "A",
        'Β' => "B",
        'Ε' => "E",
        'Ζ' => "Z",
        'Η' => "H",
        'Ι' => "I",
        'Κ' => "K",
        'Μ' => "M",
        'Ν' => "N",
        'Ο' => "O",
        'Ρ' => "P",
        'Τ' => "T",
        'Χ' => "X",
        // Letterlike symbols, some filling the gaps of the alphanumerics.
        'ℂ' => "\\mathbb{C}",
        'ℍ' => "\\mathbb{H}",
        'ℕ' => "\\mathbb{N}",
        'ℙ' => "\\mathbb{P}",
        'ℚ' => "\\mathbb{Q}",
        'ℝ' => "\\mathbb{R}",
        'ℤ' => "\\mathbb{Z}",
        'ℬ' => "\\mathcal{B}",
        'ℰ' => "\\mathcal{E}",
        'ℱ' => "\\mathcal{F}",
        'ℋ' => "\\mathcal{H}",
        'ℐ' => "\\mathcal{I}",
        'ℒ' => "\\mathcal{L}",
        'ℳ' => "\\mathcal{M}",
        'ℛ' => "\\mathcal{R}",
        'ℭ' => "\\mathfrak{C}",
        'ℌ' => "\\mathfrak{H}",
        'ℨ' => "\\mathfrak{Z}",
        'ℑ' => "\\Im",
        'ℜ' => "\\Re",
        'ℯ' => "e",
        'ℊ' => "g",
        'ℴ' => "o",
        'ℎ' => "h",
        'ℏ' => "\\hbar",
        'ℓ' => "\\ell",
        '℘' => "\\wp",
        'ℵ' => "\\aleph",
        'ℶ' => "\\beth",
        'ℷ' => "\\gimel",
        'ı' => "\\imath",
        'ȷ' => "\\jmath",
        '∂' => "\\partial",
        '∇' => "\\nabla",
        '∞' => "\\infty",
        '∅' => "\\emptyset",
        // Large operators.
        '∑' => "\\sum",
        '∏' => "\\prod",
        '∐' => "\\coprod",
        '∫' => "\\int",
        '∬' => "\\iint",
        '∭' => "\\iiint",
        '∮' => "\\oint",
        '⋃' => "\\bigcup",
        '⋂' => "\\bigcap",
        '⨁' => "\\bigoplus",
        '⨂' => "\\bigotimes",
        '⨀' => "\\bigodot",
        '⋁' => "\\bigvee",
        '⋀' => "\\bigwedge",
        '⨄' => "\\biguplus",
        '⨆' => "\\bigsqcup",
        // Binary operators.
        '±' => "\\pm",
        '∓' => "\\mp",
        '×' | '⨯' => "\\times",
        '÷' => "\\div",
        '⋅' | '·' => "\\cdot",
        '∘' => "\\circ",
        '∙' => "\\bullet",
        '∗' => "\\ast",
        '⋆' => "\\star",
        '∪' => "\\cup",
        '∩' => "\\cap",
        '⊔' => "\\sqcup",
        '⊓' => "\\sqcap",
        '∨' => "\\vee",
        '∧' => "\\wedge",
        '⊕' => "\\oplus",
        '⊖' => "\\ominus",
        '⊗' => "\\otimes",
        '⊘' => "\\oslash",
        '⊙' => "\\odot",
        '∖' => "\\setminus",
        '−' => "-",
        '†' => "\\dagger",
        '‡' => "\\ddagger",
        '≀' => "\\wr",
        '⊎' => "\\uplus",
        '⋄' => "\\diamond",
        '△' => "\\triangle",
        '▽' => "\\triangledown",
        '⊲' => "\\triangleleft",
        '⊳' => "\\triangleright",
        // Relations.
        '≤' => "\\leq",
        '≥' => "\\geq",
        '≦' => "\\leqq",
        '≧' => "\\geqq",
        '⩽' => "\\leqslant",
        '⩾' => "\\geqslant",
        '≠' => "\\neq",
        '≈' => "\\approx",
        '≡' => "\\equiv",
        '∼' => "\\sim",
        '≃' => "\\simeq",
        '≅' => "\\cong",
        '∝' => "\\propto",
        '≪' => "\\ll",
        '≫' => "\\gg",
        '∈' => "\\in",
        '∉' => "\\notin",
        '∋' => "\\ni",
        '⊂' => "\\subset",
        '⊃' => "\\supset",
        '⊆' => "\\subseteq",
        '⊇' => "\\supseteq",
        '⊊' => "\\subsetneq",
        '⊋' => "\\supsetneq",
        '⊥' => "\\perp",
        '∥' => "\\parallel",
        '∦' => "\\nparallel",
        '∣' => "\\mid",
        '∤' => "\\nmid",
        '⊢' => "\\vdash",
        '⊣' => "\\dashv",
        '⊨' => "\\models",
        '≺' => "\\prec",
        '≻' => "\\succ",
        '⪯' => "\\preceq",
        '⪰' => "\\succeq",
        '≍' => "\\asymp",
        '≐' => "\\doteq",
        '⊏' => "\\sqsubset",
        '⊐' => "\\sqsupset",
        '⊑' => "\\sqsubseteq",
        '⊒' => "\\sqsupseteq",
        '≔' => "\\coloneqq",
        '≜' => "\\triangleq",
        '≲' => "\\lesssim",
        '≳' => "\\gtrsim",
        '≮' => "\\nless",
        '≯' => "\\ngtr",
        '≰' => "\\nleq",
        '≱' => "\\ngeq",
        '≁' => "\\nsim",
        '⋈' => "\\bowtie",
        '⌣' => "\\smile",
        '⌢' => "\\frown",
        // Arrows.
        '→' => "\\to",
        '←' => "\\leftarrow",
        '↔' => "\\leftrightarrow",
        '⇒' => "\\Rightarrow",
        '⇐' => "\\Leftarrow",
        '⇔' => "\\Leftrightarrow",
        '↦' => "\\mapsto",
        '↑' => "\\uparrow",
        '↓' => "\\downarrow",
        '↕' => "\\updownarrow",
        '⇑' => "\\Uparrow",
        '⇓' => "\\Downarrow",
        '⟶' => "\\longrightarrow",
        '⟵' => "\\longleftarrow",
        '⟷' => "\\longleftrightarrow",
        '⟹' => "\\Longrightarrow",
        '⟸' => "\\Longleftarrow",
        '⟺' => "\\Longleftrightarrow",
        '⟼' => "\\longmapsto",
        '↪' => "\\hookrightarrow",
        '↩' => "\\hookleftarrow",
        '⇀' => "\\rightharpoonup",
        '↼' => "\\leftharpoonup",
        '⇌' => "\\rightleftharpoons",
        '↗' => "\\nearrow",
        '↘' => "\\searrow",
        '↖' => "\\nwarrow",
        '↙' => "\\swarrow",
        '⇝' => "\\leadsto",
        '↠' => "\\twoheadrightarrow",
        '↣' => "\\rightarrowtail",
        // Logic.
        '∀' => "\\forall",
        '∃' => "\\exists",
        '∄' => "\\nexists",
        '¬' => "\\neg",
        '⊤' => "\\top",
        '∴' => "\\therefore",
        '∵' => "\\because",
        // Delimiters.
        '⟨' => "\\langle",
        '⟩' => "\\rangle",
        '⌊' => "\\lfloor",
        '⌋' => "\\rfloor",
        '⌈' => "\\lceil",
        '⌉' => "\\rceil",
        '‖' => "\\|",
        // Dots, primes and the rest.
        '…' => "\\ldots",
        '⋯' => "\\cdots",
        '⋮' => "\\vdots",
        '⋱' => "\\ddots",
        '′' => "'",
        '″' => "''",
        '‴' => "'''",
        '°' => "^{\\circ}",
        '∠' => "\\angle",
        '√' => "\\surd",
        '♯' => "\\sharp",
        '♭' => "\\flat",
        '♮' => "\\natural",
        '★' => "\\bigstar",
        '□' => "\\square",
        '■' | '∎' => "\\blacksquare",
        '♠' => "\\spadesuit",
        '♡' => "\\heartsuit",
        '♢' => "\\diamondsuit",
        '♣' => "\\clubsuit",
        // Accents met alone, without their base.
        '\u{0302}' => "\\hat{}",
        '\u{0303}' => "\\tilde{}",
        '\u{0304}' | '\u{0305}' => "\\bar{}",
        '\u{0307}' => "\\dot{}",
        '\u{0308}' => "\\ddot{}",
        '\u{20D7}' => "\\vec{}",
        // Spaces.
        '\u{00A0}' => "~",
        '\u{2002}' => "\\enspace",
        '\u{2003}' => "\\quad",
        '\u{2004}' => "\\;",
        '\u{2005}' | '\u{205F}' => "\\:",
        '\u{2006}' | '\u{2009}' | '\u{200A}' => "\\,",
        _ => return None,
    };
    Some(tex.to_string())
}

/// A character of Unicode's Mathematical Alphanumeric Symbols as TeX:
/// `𝟏` as `\mathbf{1}`, `𝒜` as `\mathcal{A}`, an italic letter as the
/// letter itself, which is how TeX sets a letter.
fn alphanumeric(c: char) -> Option<String> {
    /// The styles of the Latin letters, in Unicode's order: bold, italic,
    /// bold italic, script, bold script, fraktur, double-struck, bold
    /// fraktur, sans-serif, sans-serif bold, sans-serif italic, sans-serif
    /// bold italic, monospace.
    const LATIN: [&[&str]; 13] = [
        &["mathbf"],
        &[],
        &["boldsymbol"],
        &["mathcal"],
        &["boldsymbol", "mathcal"],
        &["mathfrak"],
        &["mathbb"],
        &["boldsymbol", "mathfrak"],
        &["mathsf"],
        &["boldsymbol", "mathsf"],
        &["mathsf"],
        &["boldsymbol", "mathsf"],
        &["mathtt"],
    ];
    /// Bold, italic, bold italic, sans-serif bold, sans-serif bold italic:
    /// TeX has no sans-serif Greek.
    const GREEK_STYLES: [&[&str]; 5] = [
        &["boldsymbol"],
        &[],
        &["boldsymbol"],
        &["boldsymbol"],
        &["boldsymbol"],
    ];
    /// Each style's Greek, in Unicode's order.
    const GREEK: &str = "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡϴΣΤΥΦΧΨΩ∇αβγδεζηθικλμνξοπρςστυφχψω∂ϵϑϰϕϱϖ";
    /// Bold, double-struck, sans-serif, sans-serif bold, monospace.
    const DIGITS: [&[&str]; 5] = [
        &["mathbf"],
        &["mathbb"],
        &["mathsf"],
        &["boldsymbol", "mathsf"],
        &["mathtt"],
    ];
    let code = u32::from(c);
    match code {
        0x1D400..=0x1D6A3 => {
            let i = code - 0x1D400;
            let (style, letter) = ((i / 52) as usize, (i % 52) as u8);
            let letter = if letter < 26 {
                b'A' + letter
            } else {
                b'a' + letter - 26
            };
            Some(wrap(LATIN[style], &char::from(letter).to_string()))
        }
        0x1D6A4 => Some("\\imath".to_string()),
        0x1D6A5 => Some("\\jmath".to_string()),
        0x1D6A8..=0x1D7C9 => {
            let i = code - 0x1D6A8;
            let greek = GREEK.chars().nth((i % 58) as usize)?;
            let tex = symbol(greek).unwrap_or_else(|| greek.to_string());
            Some(wrap(GREEK_STYLES[(i / 58) as usize], &tex))
        }
        0x1D7CE..=0x1D7FF => {
            let i = code - 0x1D7CE;
            let digit = char::from(b'0' + (i % 10) as u8);
            Some(wrap(DIGITS[(i / 10) as usize], &digit.to_string()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A formula's MathML and the projection of its text, built together
    /// the way the app reads them: each token's text in document order.
    #[derive(Default)]
    struct Builder {
        text: String,
        len: usize,
    }

    impl Builder {
        fn token(&mut self, name: &str, text: &str) -> Node {
            let start = self.len;
            self.text.push_str(text);
            self.len += text.chars().count();
            node(name, Span::new(start, self.len), Vec::new())
        }

        fn mi(&mut self, text: &str) -> Node {
            self.token("mi", text)
        }

        fn mn(&mut self, text: &str) -> Node {
            self.token("mn", text)
        }

        fn mo(&mut self, text: &str) -> Node {
            self.token("mo", text)
        }

        fn mtext(&mut self, text: &str) -> Node {
            self.token("mtext", text)
        }

        /// Text between elements, as pretty-printed MathML has: projected,
        /// but no token's.
        fn gap(&mut self, text: &str) {
            self.text.push_str(text);
            self.len += text.chars().count();
        }

        fn el(&mut self, name: &str, children: impl FnOnce(&mut Builder) -> Vec<Node>) -> Node {
            let start = self.len;
            let children = children(self);
            node(name, Span::new(start, self.len), children)
        }

        fn space(&mut self, width: &str) -> Node {
            with(
                node("mspace", Span::new(self.len, self.len), Vec::new()),
                "width",
                width,
            )
        }

        fn projection(&self) -> Projection {
            Projection::new(self.text.clone())
        }
    }

    fn node(name: &str, span: Span, children: Vec<Node>) -> Node {
        Node {
            name: name.to_string(),
            span,
            attributes: Vec::new(),
            children,
        }
    }

    fn with(mut node: Node, attribute: &str, value: &str) -> Node {
        node.attributes
            .push((attribute.to_string(), value.to_string()));
        node
    }

    /// The display formula of the Quarto fixture as Pandoc writes it, from
    /// `\hat{p}_n(a) = \frac{1}{n} \sum_{i=1}^{n} \mathbf{1}\{X_i = a\},
    /// \qquad a \in \mathcal{A}.`, and where its summand lies.
    fn frequency() -> (Projection, Node, Span) {
        let mut f = Builder::default();
        let mut summand = Span::new(0, 0);
        let math = f.el("math", |f| {
            vec![f.el("semantics", |f| {
                vec![f.el("mrow", |f| {
                    let mut row = vec![
                        f.el("msub", |f| {
                            vec![
                                f.el("mover", |f| vec![f.mi("p"), f.mo("\u{302}")]),
                                f.mi("n"),
                            ]
                        }),
                        f.el("mrow", |f| vec![f.mo("("), f.mi("a"), f.mo(")")]),
                        f.mo("="),
                        f.el("mfrac", |f| vec![f.mn("1"), f.mi("n")]),
                        f.el("munderover", |f| {
                            vec![
                                f.mo("∑"),
                                f.el("mrow", |f| vec![f.mi("i"), f.mo("="), f.mn("1")]),
                                f.mi("n"),
                            ]
                        }),
                    ];
                    let start = f.len;
                    row.push(f.mn("𝟏"));
                    row.push(f.mo("{"));
                    row.push(f.el("msub", |f| vec![f.mi("X"), f.mi("i")]));
                    row.push(f.mo("="));
                    row.push(f.mi("a"));
                    row.push(f.mo("}"));
                    summand = Span::new(start, f.len);
                    row.push(f.mo(","));
                    row.push(f.space("2.0em"));
                    row.push(f.mi("a"));
                    row.push(f.mo("∈"));
                    row.push(f.mi("𝒜"));
                    row.push(f.mi("."));
                    row
                })]
            })]
        });
        let projection = f.projection();
        assert_eq!(projection.as_str(), "p̂n(a)=1n∑i=1n𝟏{Xi=a},a∈𝒜.");
        assert_eq!(projection.get(summand), Some("𝟏{Xi=a}"));
        (projection, math, summand)
    }

    /// Where `needle` lies in `projection`, in code points.
    fn find(projection: &Projection, needle: &str) -> Span {
        let text = projection.as_str();
        let byte = text.find(needle).unwrap();
        let start = text[..byte].chars().count();
        Span::new(start, start + needle.chars().count())
    }

    #[test]
    fn a_whole_formula_is_written_as_its_elements_say() {
        let (projection, math, _) = frequency();
        assert_eq!(
            tex(&math, &projection, math.span),
            "\\hat{p}_{n}(a)=\\frac{1}{n}\\sum_{i=1}^{n}\\mathbf{1}\\{X_{i}=a\\},\\qquad a\\in\\mathcal{A}."
        );
    }

    #[test]
    fn a_part_is_written_as_the_elements_it_covers() {
        let (projection, math, summand) = frequency();
        assert_eq!(tex(&math, &projection, summand), "\\mathbf{1}\\{X_{i}=a\\}");
        // From the upper limit of the sum into the summand: what is covered
        // of each, one after the other.
        let upper = find(&projection, "n𝟏");
        assert_eq!(
            tex(
                &math,
                &projection,
                Span::new(upper.start, summand.start + 3)
            ),
            "n\\mathbf{1}\\{X"
        );
        // A space between covered elements is kept; one at an edge is not.
        let space = find(&projection, ",a∈");
        assert_eq!(tex(&math, &projection, space), ",\\qquad a\\in");
        assert_eq!(
            tex(&math, &projection, Span::new(space.start, space.start + 1)),
            ","
        );
    }

    #[test]
    fn a_selection_takes_whole_tokens() {
        let mut f = Builder::default();
        let math = f.el("math", |f| {
            f.gap("\n  ");
            let row = f.el("mrow", |f| {
                vec![
                    f.mi("sin"),
                    f.mo("\u{2061}"),
                    f.mi("x"),
                    f.mo("+"),
                    f.mn("12"),
                ]
            });
            f.gap("\n");
            vec![row]
        });
        let projection = f.projection();
        // Half of `sin` is all of it; half of 12 is 12.
        let si = find(&projection, "si");
        assert_eq!(math.snap(si), find(&projection, "sin"));
        let plus_one = find(&projection, "+1");
        assert_eq!(math.snap(plus_one), find(&projection, "+12"));
        // Every token, without the white space around them, is the whole
        // formula, white space and all.
        let tokens = find(&projection, "sin\u{2061}x+12");
        assert_eq!(math.snap(tokens), math.span);
        // White space alone holds no token.
        assert!(math.snap(Span::new(0, 2)).is_empty());
    }

    #[test]
    fn accents_names_and_limits() {
        let mut f = Builder::default();
        let math = f.el("math", |f| {
            vec![
                f.el("mover", |f| vec![f.mi("p"), f.mo("^")]),
                f.el("mover", |f| {
                    vec![f.el("mrow", |f| vec![f.mi("A"), f.mi("B")]), f.mo("‾")]
                }),
                f.mi("sin"),
                f.mo("\u{2061}"),
                f.mi("x"),
                f.mo("Var"),
                with(f.mi("d"), "mathvariant", "normal"),
                f.mi("x"),
                f.el("munder", |f| {
                    vec![
                        f.mo("lim"),
                        f.el("mrow", |f| vec![f.mi("n"), f.mo("→"), f.mi("∞")]),
                    ]
                }),
                f.el("munder", |f| vec![f.mo("argmax"), f.mi("θ")]),
                f.el("msup", |f| vec![f.mi("f"), f.mo("′")]),
                f.el("mover", |f| vec![f.mo("→"), f.mtext("f")]),
            ]
        });
        let projection = f.projection();
        assert_eq!(
            tex(&math, &projection, math.span),
            "\\hat{p}\\overline{AB}\\sin x\\operatorname{Var}\\mathrm{d}x\\lim_{n\\to\\infty}\
             \\operatorname*{argmax}_{\\theta}f'\\overset{\\text{f}}{\\to}"
        );
    }

    #[test]
    fn symbols_have_their_tex_names() {
        let mut f = Builder::default();
        let math = f.el("math", |f| {
            [
                "α", "ε", "ϕ", "Ω", "ℝ", "𝔉", "𝐱", "𝑥", "𝟏", "𝒜", "≤", "⊆", "∀", "⟨", "☃",
            ]
            .iter()
            .map(|text| f.mi(text))
            .collect()
        });
        let projection = f.projection();
        assert_eq!(
            tex(&math, &projection, math.span),
            "\\alpha\\varepsilon\\phi\\Omega\\mathbb{R}\\mathfrak{F}\\mathbf{x}x\\mathbf{1}\
             \\mathcal{A}\\leq\\subseteq\\forall\\langle☃"
        );
        // A variant named by an attribute rather than by the character, as
        // KaTeX writes it.
        let mut f = Builder::default();
        let math = f.el("math", |f| {
            vec![
                with(f.mn("1"), "mathvariant", "bold"),
                with(f.mi("A"), "mathvariant", "script"),
                with(f.mi("Δ"), "mathvariant", "normal"),
            ]
        });
        assert_eq!(
            tex(&math, &f.projection(), math.span),
            "\\mathbf{1}\\mathcal{A}\\Delta"
        );
    }

    #[test]
    fn fractions_roots_tables_text_and_spaces() {
        let mut f = Builder::default();
        let math = f.el("math", |f| {
            vec![
                f.el("msup", |f| {
                    vec![f.el("mfrac", |f| vec![f.mn("1"), f.mi("n")]), f.mn("2")]
                }),
                with(
                    f.el("mfrac", |f| vec![f.mi("n"), f.mi("k")]),
                    "linethickness",
                    "0",
                ),
                f.el("msqrt", |f| vec![f.mi("x"), f.mo("+"), f.mn("1")]),
                f.el("mroot", |f| vec![f.mi("x"), f.mn("3")]),
                f.el("mtable", |f| {
                    vec![
                        f.el("mtr", |f| {
                            vec![
                                f.el("mtd", |f| vec![f.mn("1")]),
                                f.el("mtd", |f| vec![f.mn("0")]),
                            ]
                        }),
                        f.el("mtr", |f| {
                            vec![
                                f.el("mtd", |f| vec![f.mn("0")]),
                                f.el("mtd", |f| vec![f.mn("1")]),
                            ]
                        }),
                    ]
                }),
                f.mtext(" if 50% & {x} "),
                f.space("0.167em"),
                f.mi("y"),
                f.space("1em"),
                f.mi("z"),
            ]
        });
        let projection = f.projection();
        assert_eq!(
            tex(&math, &projection, math.span),
            "{\\frac{1}{n}}^{2}{n \\atop k}\\sqrt{x+1}\\sqrt[3]{x}\
             \\begin{matrix} 1 & 0 \\\\ 0 & 1 \\end{matrix}\\text{ if 50\\% \\& \\{x\\} }\\,y\\quad z"
        );
    }

    #[test]
    fn a_control_word_is_kept_apart_from_a_letter_after_it() {
        let mut out = String::new();
        push(&mut out, "\\in");
        push(&mut out, "a");
        push(&mut out, "\\\\");
        push(&mut out, "b");
        assert_eq!(out, "\\in a\\\\b");
        assert!(atom("\\hat{p}"));
        assert!(atom("\\alpha"));
        assert!(atom("\\{"));
        assert!(!atom("\\frac{1}{n}"));
        assert!(!atom("ab"));
    }
}
