//! The colour of an annotation, carried as the Recommendation's styles
//! (§4.4): the annotation's own stylesheet, embedded as a `CssStylesheet`,
//! and a `styleClass` on each of its targets naming the rule that colours it.
//!
//! A colour is a hue and nothing else. Four are named: a square tetrad on
//! the OKLCH colour wheel, a quarter turn apart from the yellow of the first
//! highlights, as far from one another as four hues can be: yellow, aqua,
//! blue and pink. Any other hue is named by its degrees, `hue-217`.
//! Lightness, chroma and opacity are not the reader's to choose: they show
//! how many annotations cover a stretch of text ([`Colour::shades`]), in
//! every hue alike.
//!
//! An annotation without a style is yellow, as every annotation was before
//! there were colours, so yellow is written as no style at all and a file of
//! yellow annotations is what it was. A `styleClass` this tool did not write
//! is kept as it came, and read as yellow.

use serde_json::{Value, json};

use crate::model::{Annotation, Body, OneOrMany, Target};

/// A hue, in whole degrees around the OKLCH colour wheel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Colour(u16);

impl Default for Colour {
    fn default() -> Self {
        Colour::YELLOW
    }
}

impl Colour {
    /// The yellow of the first highlights: translucent `rgb(255 200 0)`.
    pub const YELLOW: Colour = Colour(94);
    pub const AQUA: Colour = Colour(184);
    pub const BLUE: Colour = Colour(274);
    pub const PINK: Colour = Colour(4);

    /// The named colours, round the wheel from yellow, with their names.
    pub const NAMED: [(&'static str, Colour); 4] = [
        ("yellow", Colour::YELLOW),
        ("aqua", Colour::AQUA),
        ("blue", Colour::BLUE),
        ("pink", Colour::PINK),
    ];

    /// The colour of hue `degrees`, taken round the wheel.
    pub fn from_hue(degrees: i64) -> Colour {
        Colour(degrees.rem_euclid(360) as u16)
    }

    pub fn hue(self) -> u16 {
        self.0
    }

    /// Its name, if it is one of the four.
    pub fn name(self) -> Option<&'static str> {
        Colour::NAMED
            .iter()
            .find(|(_, colour)| *colour == self)
            .map(|(name, _)| *name)
    }

    /// The class it is written as: its name, or `hue-` and its degrees.
    pub fn class(self) -> String {
        match self.name() {
            Some(name) => name.to_string(),
            None => format!("hue-{}", self.0),
        }
    }

    /// The colour a class of this tool's names.
    pub fn from_class(class: &str) -> Option<Colour> {
        if let Some(&(_, colour)) = Colour::NAMED.iter().find(|(name, _)| *name == class) {
            return Some(colour);
        }
        let degrees: u16 = class.strip_prefix("hue-")?.parse().ok()?;
        (degrees < 360 && degrees.to_string() == class["hue-".len()..]).then_some(Colour(degrees))
    }

    /// Its stylesheet, for any tool that renders styles: the rule of its
    /// class, in its first shade.
    pub fn css(self) -> String {
        format!(
            ".{} {{ background-color: {} }}",
            self.class(),
            self.shades()[0].css()
        )
    }

    /// Its shades, for text that one, two, three, or four or more
    /// annotations cover: the same hue, darker with each, as strokes of a
    /// translucent highlighter are where they cross.
    ///
    /// The first is as light as the yellow of the first highlights, or, for
    /// a hue that would be too pale for its colour to show at that
    /// lightness, as light as gives it a chroma of 0.075 in OKLCH. Each next
    /// one is darker by a contrast of 1.33, WCAG's measure, so that a word
    /// annotated inside an annotated paragraph is seen at a glance; black
    /// text stays readable on the last.
    pub fn shades(self) -> [Paint; SHADES] {
        let hue = f64::from(self.0);
        let mut lightness = first_lightness(hue);
        let mut shades = [Paint::default(); SHADES];
        for level in 0..SHADES {
            if level > 0 {
                let previous = luminance(shades[level - 1].over_white());
                lightness = lightness_for((previous + 0.05) / STEP - 0.05, hue, CHROMA[level]);
            }
            shades[level] =
                Paint::over_white_as(colour(lightness, hue, CHROMA[level]), OPACITY[level]);
        }
        shades
    }
}

/// How many shades a colour has.
pub const SHADES: usize = 4;

/// How light a first shade is at most, in OKLCH: the yellow of the first
/// highlights.
const TOP: f64 = 0.92;
/// The chroma a first shade has at least, so that its hue shows.
const LEAST_CHROMA: f64 = 0.075;
/// The contrast from one shade to the next.
const STEP: f64 = 1.33;
/// The most chroma each shade takes, where the gamut allows it.
const CHROMA: [f64; SHADES] = [0.125, 0.16, 0.17, 0.18];
/// The least opacity of each shade, more where more annotations cover.
const OPACITY: [f64; SHADES] = [0.5, 0.8, 0.88, 0.92];

/// A colour to paint with, translucent over the page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Paint {
    pub rgb: [u8; 3],
    /// Opacity, to two decimals.
    pub alpha: f64,
}

impl Paint {
    /// As CSS: `rgb(255 200 0 / 0.5)`.
    pub fn css(self) -> String {
        let [r, g, b] = self.rgb;
        format!("rgb({r} {g} {b} / {})", self.alpha)
    }

    /// How it looks over white, in sRGB from 0 to 1.
    pub fn over_white(self) -> [f64; 3] {
        self.rgb
            .map(|channel| self.alpha * f64::from(channel) / 255.0 + (1.0 - self.alpha))
    }

    /// The paint that looks like `colour` over white, as translucent as
    /// `opacity` allows: more opaque where the colour is too deep for that.
    fn over_white_as(colour: [f64; 3], opacity: f64) -> Paint {
        let least = colour.iter().copied().fold(1.0, f64::min);
        // Up to two decimals, and not past them for want of precision.
        let alpha = (opacity.max(1.0 - least) * 100.0 - 1e-9).ceil() / 100.0;
        Paint {
            rgb: colour
                .map(|c| (((c - (1.0 - alpha)) / alpha).clamp(0.0, 1.0) * 255.0).round() as u8),
            alpha,
        }
    }
}

// ------------------------------------------------------------- colour maths

/// OKLCH to linear sRGB (Björn Ottosson's OKLab).
fn linear(lightness: f64, chroma: f64, hue: f64) -> [f64; 3] {
    let (a, b) = (
        chroma * hue.to_radians().cos(),
        chroma * hue.to_radians().sin(),
    );
    let l = (lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (lightness - 0.089_484_177_5 * a - 1.291_485_548_0 * b).powi(3);
    [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s,
    ]
}

fn in_gamut(rgb: [f64; 3]) -> bool {
    rgb.iter().all(|&c| (-1e-7..=1.0 + 1e-7).contains(&c))
}

/// The most chroma up to `cap` that `lightness` and `hue` have in sRGB.
fn most_chroma(lightness: f64, hue: f64, cap: f64) -> f64 {
    if in_gamut(linear(lightness, cap, hue)) {
        return cap;
    }
    let (mut low, mut high) = (0.0, cap);
    for _ in 0..40 {
        let middle = (low + high) / 2.0;
        if in_gamut(linear(lightness, middle, hue)) {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

fn encode(c: f64) -> f64 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn decode(c: f64) -> f64 {
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// The sRGB colour of `lightness` and `hue`, with as much chroma up to `cap`
/// as fits.
fn colour(lightness: f64, hue: f64, cap: f64) -> [f64; 3] {
    linear(lightness, most_chroma(lightness, hue, cap), hue).map(encode)
}

/// Relative luminance, as WCAG measures it.
pub fn luminance(srgb: [f64; 3]) -> f64 {
    let [r, g, b] = srgb.map(decode);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Contrast ratio, as WCAG measures it: from 1 to 21.
pub fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// How light the first shade of `hue` is.
fn first_lightness(hue: f64) -> f64 {
    if most_chroma(TOP, hue, LEAST_CHROMA) >= LEAST_CHROMA {
        return TOP;
    }
    let (mut low, mut high) = (0.5, TOP);
    for _ in 0..40 {
        let middle = (low + high) / 2.0;
        if most_chroma(middle, hue, LEAST_CHROMA) >= LEAST_CHROMA {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

/// The lightness at which `hue`, with as much chroma up to `cap` as fits,
/// has luminance `target`.
fn lightness_for(target: f64, hue: f64, cap: f64) -> f64 {
    let (mut low, mut high) = (0.2, 1.0);
    for _ in 0..50 {
        let middle = (low + high) / 2.0;
        if luminance(colour(middle, hue, cap)) < target {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low + high) / 2.0
}

// ------------------------------------------------------- on the annotation

impl Annotation {
    /// Its colour: the one its first target's class names, yellow without
    /// one of this tool's.
    pub fn colour(&self) -> Colour {
        self.specific_targets()
            .find_map(|target| target.style_class.as_ref()?.first().cloned())
            .and_then(|class| Colour::from_class(&class))
            .unwrap_or_default()
    }

    /// The same annotation in `colour`: for one being made.
    pub fn with_colour(mut self, colour: Colour) -> Self {
        self.write_colour(colour);
        self
    }

    /// Colour it `colour`, recording the change at `now`.
    pub fn set_colour(&mut self, colour: Colour, now: String) {
        self.write_colour(colour);
        self.modified = Some(now);
    }

    /// Yellow takes the style away; any other colour is the annotation's
    /// own stylesheet and its targets' class, which the REC requires to come
    /// together. A stylesheet that bodies' classes still need stays.
    fn write_colour(&mut self, colour: Colour) {
        let class = (colour != Colour::default()).then(|| colour.class());
        for target in self.target_resources_mut() {
            target.style_class = class.clone().map(OneOrMany::One);
        }
        self.stylesheet = match class {
            Some(_) => Some(json!({ "type": "CssStylesheet", "value": colour.css() })),
            None if self.bodies_have_classes() => self.stylesheet.take(),
            None => None,
        };
    }

    fn target_resources_mut(&mut self) -> impl Iterator<Item = &mut crate::SpecificResource> {
        let targets: &mut [Target] = match &mut self.target {
            OneOrMany::Many(targets) => targets,
            OneOrMany::One(target) => std::slice::from_mut(target),
        };
        targets.iter_mut().filter_map(|target| match target {
            Target::Specific(resource) => Some(resource),
            Target::Other(_) => None,
        })
    }

    fn bodies_have_classes(&self) -> bool {
        self.body.iter().flatten().any(|body| match body {
            Body::Other(Value::Object(body)) => body.contains_key("styleClass"),
            _ => false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Projection, Span, select};

    const WHITE: [f64; 3] = [1.0; 3];
    const BLACK: [f64; 3] = [0.0; 3];

    /// OKLCH chroma of an sRGB colour.
    fn chroma(srgb: [f64; 3]) -> f64 {
        let [r, g, b] = srgb.map(decode);
        let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
        let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
        let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
        let a = 1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s;
        let b = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s;
        a.hypot(b)
    }

    #[test]
    fn every_hue_darkens_visibly_with_every_overlap_and_stays_readable() {
        for hue in 0..360 {
            let shades = Colour::from_hue(hue).shades().map(Paint::over_white);
            for pair in shades.windows(2) {
                let step = contrast(pair[0], pair[1]);
                assert!(step >= 1.3, "hue {hue}: a step of only {step:.3}");
            }
            let text = contrast(BLACK, shades[SHADES - 1]);
            assert!(
                text >= 5.0,
                "hue {hue}: black text at {text:.2} on the last"
            );
            // The first is light, as a highlighter's stroke, and coloured:
            // lightest in yellow and aqua, darker in blue and pink, whose
            // colour would not show at yellow's lightness.
            let first = contrast(WHITE, shades[0]);
            assert!((1.15..1.7).contains(&first), "hue {hue}: {first:.3}");
            assert!(chroma(shades[0]) >= 0.07, "hue {hue}: too grey");
        }
    }

    #[test]
    fn yellow_begins_as_the_first_highlights_did() {
        let first = Colour::YELLOW.shades()[0];
        assert_eq!(first.alpha, 0.5);
        let [r, g, b] = first.rgb;
        assert_eq!(r, 255);
        assert!((198..=202).contains(&g), "{g}");
        assert!(b <= 10, "{b}");
    }

    #[test]
    fn the_four_named_are_a_quarter_turn_apart() {
        let hues: Vec<u16> = Colour::NAMED.iter().map(|(_, c)| c.hue()).collect();
        for (i, hue) in hues.iter().enumerate() {
            let next = hues[(i + 1) % hues.len()];
            assert_eq!((next + 360 - hue) % 360, 90);
        }
        assert_eq!(Colour::default(), Colour::YELLOW);
        assert_eq!(Colour::AQUA.name(), Some("aqua"));
    }

    #[test]
    fn a_class_names_its_colour_and_nothing_else() {
        for hue in 0..360 {
            let colour = Colour::from_hue(hue);
            assert_eq!(Colour::from_class(&colour.class()), Some(colour));
        }
        assert_eq!(Colour::from_hue(-90), Colour::from_hue(270));
        assert_eq!(Colour::from_class("hue-217"), Some(Colour::from_hue(217)));
        assert_eq!(Colour::from_class("blue"), Some(Colour::BLUE));
        for other in [
            "red", "hue-360", "hue-", "hue-07", "hue-+7", "hue-x", "Hue-7",
        ] {
            assert_eq!(Colour::from_class(other), None, "{other}");
        }
        assert!(
            Colour::AQUA
                .css()
                .starts_with(".aqua { background-color: rgb(")
        );
    }

    fn annotation() -> Annotation {
        let projection = Projection::new("Let the alphabet be finite.");
        let target = select(&projection, Span::new(8, 16))
            .unwrap()
            .into_target("http://example.org/doc".to_string(), None);
        Annotation::new(
            "urn:uuid:1".to_string(),
            "2026-12-15T10:00:00Z".to_string(),
            None,
            target,
            "",
        )
    }

    #[test]
    fn a_colour_is_a_stylesheet_and_a_class_on_the_target() {
        let made = annotation().with_colour(Colour::AQUA);
        assert_eq!(made.modified, None);
        let json = serde_json::to_value(&made).unwrap();
        assert_eq!(json["stylesheet"]["type"], "CssStylesheet");
        assert_eq!(json["stylesheet"]["value"], Colour::AQUA.css());
        assert_eq!(json["target"]["styleClass"], "aqua");
        let read: Annotation = serde_json::from_value(json).unwrap();
        assert_eq!(read.colour(), Colour::AQUA);

        let mut custom = read;
        custom.set_colour(Colour::from_hue(217), "2026-12-15T11:00:00Z".to_string());
        assert_eq!(custom.colour(), Colour::from_hue(217));
        assert_eq!(custom.modified.as_deref(), Some("2026-12-15T11:00:00Z"));
        let json = serde_json::to_value(&custom).unwrap();
        assert_eq!(json["target"]["styleClass"], "hue-217");
        assert!(
            json["stylesheet"]["value"]
                .as_str()
                .unwrap()
                .starts_with(".hue-217 {")
        );
    }

    #[test]
    fn yellow_is_no_style_at_all() {
        let plain = serde_json::to_value(annotation()).unwrap();
        let mut annotation = annotation().with_colour(Colour::PINK);
        annotation.set_colour(Colour::YELLOW, "2026-12-15T11:00:00Z".to_string());
        assert_eq!(annotation.colour(), Colour::YELLOW);
        let mut json = serde_json::to_value(&annotation).unwrap();
        json.as_object_mut().unwrap().remove("modified");
        assert_eq!(json, plain);
    }

    #[test]
    fn another_tool_s_style_is_kept_and_read_as_yellow() {
        let theirs = json!({
            "@context": "http://www.w3.org/ns/anno.jsonld",
            "id": "http://example.org/anno35",
            "type": "Annotation",
            "stylesheet": {"type": "CssStylesheet", "value": ".red { color: red }"},
            "body": "http://example.org/body1",
            "target": {"source": "http://example.org/target1", "styleClass": "red"}
        });
        let annotation: Annotation = serde_json::from_value(theirs.clone()).unwrap();
        assert_eq!(annotation.colour(), Colour::YELLOW);
        assert_eq!(serde_json::to_value(&annotation).unwrap(), theirs);
    }

    #[test]
    fn a_stylesheet_that_a_body_still_needs_stays() {
        let mut annotation: Annotation = serde_json::from_value(json!({
            "id": "http://example.org/anno36",
            "type": "Annotation",
            "stylesheet": {"type": "CssStylesheet", "value": ".big { font-size: 2em }"},
            "body": {"source": "http://example.org/image", "styleClass": "big"},
            "target": {"source": "http://example.org/target1", "styleClass": "big"}
        }))
        .unwrap();
        annotation.set_colour(Colour::YELLOW, "2026-12-15T11:00:00Z".to_string());
        let json = serde_json::to_value(&annotation).unwrap();
        assert!(json["target"].get("styleClass").is_none());
        assert_eq!(json["stylesheet"]["value"], ".big { font-size: 2em }");
    }
}
