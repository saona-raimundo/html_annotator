//! A region of an image: a rectangle in whole percent of its width and
//! height, as a media fragment gives one, `xywh=percent:x,y,w,h` (Media
//! Fragments URI 1.0 §4.2.2, a W3C Recommendation).
//!
//! A comment on part of a figure targets the image by its CSS selector,
//! refined (Web Annotation Data Model §4.2.9) by a `FragmentSelector`
//! (§4.2.1) whose value is the region's fragment and which `conformsTo`
//! [`MEDIA_FRAGMENTS`].
//!
//! In percent, not pixels: relative to the image's own size, so a region
//! holds wherever and however large the image is shown. In whole numbers,
//! since the fragment's grammar has no others: a region is a percent of the
//! image at the finest, and one drawn is widened to the whole percents
//! around it.

/// What a media fragment conforms to: the `conformsTo` of its
/// `FragmentSelector` (§4.2.1).
pub const MEDIA_FRAGMENTS: &str = "http://www.w3.org/TR/media-frags/";

/// A rectangle of an image in whole percent of its width (`x`, `w`) and
/// height (`y`, `h`), within it and not empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Region {
    x: u8,
    y: u8,
    w: u8,
    h: u8,
}

impl Region {
    /// The region `w` wide and `h` high at `(x, y)`, if it is within the
    /// image and not empty, as Media Fragments asks of one in percent.
    pub fn new(x: u8, y: u8, w: u8, h: u8) -> Option<Region> {
        let within = u16::from(x) + u16::from(w) <= 100 && u16::from(y) + u16::from(h) <= 100;
        (w > 0 && h > 0 && within).then_some(Region { x, y, w, h })
    }

    /// The smallest region that holds the rectangle from `(left, top)` to
    /// `(right, bottom)`, given in fractions of the image's width and height,
    /// corners in either order, and clipped to the image. `None` when nothing
    /// of it is on the image.
    pub fn around(left: f64, top: f64, right: f64, bottom: f64) -> Option<Region> {
        // To a millionth of a percent first, so that 0.14 of the width,
        // 14.000000000000002 percent in floating point, is not widened to
        // 15, nor 0.29, 28.999999999999996 percent, to 28.
        let percent = |fraction: f64| ((fraction * 1e8).round() / 1e6).clamp(0.0, 100.0);
        let (x0, x1) = (percent(left.min(right)), percent(left.max(right)));
        let (y0, y1) = (percent(top.min(bottom)), percent(top.max(bottom)));
        if !(x1 > x0 && y1 > y0) {
            return None;
        }
        let (x, y) = (x0.floor(), y0.floor());
        Region::new(
            x as u8,
            y as u8,
            (x1.ceil() - x) as u8,
            (y1.ceil() - y) as u8,
        )
    }

    /// It as a media fragment: `xywh=percent:x,y,w,h`.
    pub fn fragment(&self) -> String {
        format!("xywh=percent:{},{},{},{}", self.x, self.y, self.w, self.h)
    }

    /// The region a media fragment selects, if `fragment` is one in percent
    /// as the grammar has it: four whole numbers, for a region within the
    /// image and not empty. A region in pixels, the fragment's default unit,
    /// is not read: it needs the image's own size, which this crate has not.
    pub fn parse(fragment: &str) -> Option<Region> {
        let values = fragment.strip_prefix("xywh=percent:")?;
        let mut numbers = values.split(',').map(|number| {
            if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            number.parse::<u8>().ok()
        });
        let mut next = || numbers.next().flatten();
        let (x, y, w, h) = (next()?, next()?, next()?, next()?);
        if numbers.next().is_some() {
            return None;
        }
        Region::new(x, y, w, h)
    }

    /// Its edges in fractions of the image's width and height: left, top,
    /// right and bottom.
    pub fn fractions(&self) -> (f64, f64, f64, f64) {
        let fraction = |a: u8, b: u8| f64::from(u16::from(a) + u16::from(b)) / 100.0;
        (
            fraction(self.x, 0),
            fraction(self.y, 0),
            fraction(self.x, self.w),
            fraction(self.y, self.h),
        )
    }

    /// Where it lies, for a reader: `10–30% across, 20–60% down`.
    pub fn describe(&self) -> String {
        format!(
            "{}–{}% across, {}–{}% down",
            self.x,
            u16::from(self.x) + u16::from(self.w),
            self.y,
            u16::from(self.y) + u16::from(self.h)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(x: u8, y: u8, w: u8, h: u8) -> Region {
        Region::new(x, y, w, h).unwrap()
    }

    #[test]
    fn a_rectangle_drawn_is_widened_to_the_whole_percents_around_it() {
        assert_eq!(
            Region::around(0.105, 0.2, 0.295, 0.6),
            Some(region(10, 20, 20, 40))
        );
        // Not by a rounding error: 0.29 is 29 percent, not 28.999999999999996,
        // and 0.14 is 14, not 14.000000000000002.
        assert_eq!(
            Region::around(0.29, 0.07, 0.57, 0.14),
            Some(region(29, 7, 28, 7))
        );
        assert_eq!(
            Region::around(0.7, 0.1, 0.9, 0.7),
            Some(region(70, 10, 20, 60))
        );
        // Drawn from any corner.
        assert_eq!(
            Region::around(0.3, 0.6, 0.1, 0.2),
            Some(region(10, 20, 20, 40))
        );
        // A sliver is a percent.
        assert_eq!(
            Region::around(0.5, 0.5, 0.5001, 0.5001),
            Some(region(50, 50, 1, 1))
        );
    }

    #[test]
    fn a_rectangle_drawn_past_the_image_is_clipped_to_it() {
        assert_eq!(
            Region::around(-0.5, -0.2, 0.25, 0.25),
            Some(region(0, 0, 25, 25))
        );
        assert_eq!(
            Region::around(0.9, 0.95, 1.5, 3.0),
            Some(region(90, 95, 10, 5))
        );
        // Nothing of it on the image, or nothing at all.
        assert_eq!(Region::around(1.2, 0.1, 1.5, 0.5), None);
        assert_eq!(Region::around(0.2, 0.1, 0.2, 0.5), None);
        assert_eq!(Region::around(f64::NAN, 0.1, 0.4, 0.5), None);
    }

    #[test]
    fn a_region_is_written_and_read_as_a_media_fragment_in_percent() {
        let r = region(10, 20, 30, 40);
        assert_eq!(r.fragment(), "xywh=percent:10,20,30,40");
        assert_eq!(Region::parse(&r.fragment()), Some(r));
        assert_eq!(
            Region::parse("xywh=percent:0,0,100,100"),
            Some(region(0, 0, 100, 100))
        );
        assert_eq!(
            Region::parse("xywh=percent:05,0,10,10"),
            Some(region(5, 0, 10, 10))
        );
        assert_eq!(r.fractions(), (0.1, 0.2, 0.4, 0.6));
        assert_eq!(r.describe(), "10–40% across, 20–60% down");
    }

    #[test]
    fn what_is_not_a_region_in_percent_is_not_read_as_one() {
        for fragment in [
            // Pixels, said or by default: they need the image's size.
            "xywh=160,120,320,240",
            "xywh=pixel:160,120,320,240",
            // Not the grammar's whole numbers.
            "xywh=percent:10.5,20,30,40",
            "xywh=percent:10,20,30",
            "xywh=percent:10,20,30,40,50",
            "xywh=percent: 10,20,30,40",
            "xywh=percent:-10,20,30,40",
            "xywh=percent:,20,30,40",
            // Empty, or not within the image.
            "xywh=percent:10,20,0,40",
            "xywh=percent:80,0,30,10",
            "xywh=percent:0,0,1000,10",
            // Other fragments.
            "t=30,60",
            "para5",
            "",
        ] {
            assert_eq!(Region::parse(fragment), None, "{fragment}");
        }
        assert_eq!(Region::new(0, 0, 0, 10), None);
        assert_eq!(Region::new(99, 0, 2, 10), None);
    }
}
