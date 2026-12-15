//! Picking an element to comment on, as the browsers' own *Pick an element*
//! does it (Ctrl+Shift+C in Firefox's developer tools): while picking, the
//! element under the pointer is outlined, with what it is beside it; a
//! click takes it, Escape gives up, and ↑ and ↓ climb to its parent and
//! back. Started from the bar, or with `e`. On an image, a drawing, a canvas
//! or a video, a drag draws a rectangle instead, and takes that region of
//! it.
//!
//! A comment on an element targets it by a CSS selector (Web Annotation
//! Data Model §4.2.2), its id or a path to it (`dom::css_path`); one on a
//! region, by the image's selector refined (§4.2.9) by a media fragment,
//! `xywh=percent:…` (§4.2.1).

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::Element;

use super::{Editing, Hovered, Overlay, Ui, close_menus};
use crate::dom;

/// How far the pointer moves, in pixels, before a press on an image is a
/// drawing rather than a click.
const DRAG: f64 = 4.0;

impl Ui {
    /// Start picking an element of the open document.
    pub fn start_picking(&self) {
        let root = self
            .frame
            .with_value(|frame| frame.as_ref().and_then(|f| f.document.document_element()));
        let Some(root) = root else {
            return;
        };
        close_menus(None);
        self.overlay.set(Overlay::None);
        let _ = root.set_attribute(dom::PICKING_ATTRIBUTE, "");
        self.picking.set(true);
    }

    /// Stop picking, having taken an element or not.
    pub fn stop_picking(&self) {
        if !self.picking.get_untracked() {
            return;
        }
        self.hover(None);
        self.trail.set_value(Vec::new());
        self.drawing.set_value(None);
        self.drawn.set(None);
        self.frame.with_value(|frame| {
            if let Some(root) = frame.as_ref().and_then(|f| f.document.document_element()) {
                let _ = root.remove_attribute(dom::PICKING_ATTRIBUTE);
            }
        });
        self.picking.set(false);
    }

    /// The pointer is at `(x, y)` of the frame: the element there is the one
    /// to take. Not the root or the body, which are the whole document; and
    /// of a drawing or a formula, the whole of it, not one of its shapes or
    /// symbols, which a reader rarely means (↑ climbs on from there).
    pub(super) fn point(&self, x: f64, y: f64) {
        let element = self.frame.with_value(|frame| {
            frame
                .as_ref()
                .and_then(|f| f.document.element_from_point(x as f32, y as f32))
        });
        let element = element
            .map(whole)
            .filter(|element| !matches!(element.local_name().as_str(), "html" | "body"));
        self.trail.set_value(Vec::new());
        self.hover(element);
    }

    /// Take the parent of the element outlined, if it is not the body.
    pub(super) fn climb(&self) {
        let Some(current) = self.candidate.with_value(Clone::clone) else {
            return;
        };
        let Some(parent) = current
            .parent_element()
            .filter(|parent| !matches!(parent.local_name().as_str(), "html" | "body"))
        else {
            return;
        };
        self.trail.update_value(|trail| trail.push(current));
        self.hover(Some(parent));
    }

    /// Back down to the element climbed from.
    pub(super) fn descend(&self) {
        if let Some(child) = self.trail.try_update_value(Vec::pop).flatten() {
            self.hover(Some(child));
        }
    }

    /// Outline `element` as the one to take, and say what it is.
    fn hover(&self, element: Option<Element>) {
        if let Some(before) = self.candidate.with_value(Clone::clone) {
            let _ = before.remove_attribute(dom::PICK);
        }
        match &element {
            Some(element) => {
                let _ = element.set_attribute(dom::PICK, "");
                self.hovered.set(Some(Hovered {
                    name: label(element),
                    rect: dom::rect_of(element),
                    drawable: dom::drawable(element),
                }));
            }
            None => self.hovered.set(None),
        }
        self.candidate.set_value(element);
    }

    /// Take the element outlined: stop picking and write a comment on it.
    pub(super) fn take(&self) {
        let picked = self.candidate.with_value(Clone::clone);
        let css = self.frame.with_value(|frame| {
            let f = frame.as_ref()?;
            Some(dom::css_path(&f.document, picked.as_ref()?))
        });
        self.stop_picking();
        if let Some(css) = css {
            self.draft.set(String::new());
            self.overlay.set(Overlay::Editor(Editing::NewElement(css)));
        }
    }

    /// Take `region` of `element`: stop picking and write a comment on it.
    fn take_region(&self, element: &Element, region: html_annotator::Region) {
        let css = self
            .frame
            .with_value(|frame| Some(dom::css_path(&frame.as_ref()?.document, element)));
        self.stop_picking();
        if let Some(css) = css {
            self.draft.set(String::new());
            self.overlay
                .set(Overlay::Editor(Editing::NewRegion(css, region)));
        }
    }

    /// Write a note on the whole document.
    pub fn note_on_document(&self) {
        if self.reading.with_untracked(Option::is_none) {
            return;
        }
        self.stop_picking();
        self.draft.set(String::new());
        self.overlay.set(Overlay::Editor(Editing::NewDocument));
    }
}

/// The outermost drawing or formula `element` is in, or `element` itself.
fn whole(element: Element) -> Element {
    let mut outer = element.clone();
    let mut at = Some(element);
    while let Some(inside) = at {
        if matches!(
            inside.local_name().as_str(),
            "svg" | "math" | "mjx-container"
        ) || inside.class_list().contains("katex")
        {
            outer = inside.clone();
        }
        at = inside.parent_element();
    }
    outer
}

/// An element as the browsers' pickers name it: its tag, `#` its id, `.`
/// its first class. The class by its attribute: an SVG element's
/// `className` is an object, not text.
fn label(element: &Element) -> String {
    let mut label = element.local_name();
    let id = element.id();
    let class = element.get_attribute("class").unwrap_or_default();
    if !id.is_empty() {
        label.push('#');
        label.push_str(&id);
    } else if let Some(class) = class.split_whitespace().next() {
        label.push('.');
        label.push_str(class);
    }
    label
}

/// The keys while picking: Escape gives up, Enter takes, ↑ and ↓ climb and
/// come back. Whether `event` was one, and taken.
pub(super) fn keys(ui: &Ui, event: &web_sys::KeyboardEvent) -> bool {
    if !ui.picking.get_untracked() {
        return false;
    }
    match event.key().as_str() {
        "Escape" => ui.stop_picking(),
        "Enter" => ui.take(),
        "ArrowUp" => ui.climb(),
        "ArrowDown" => ui.descend(),
        _ => return false,
    }
    event.prevent_default();
    true
}

/// Where a pointer event is, in the frame's viewport.
fn at(event: &web_sys::Event) -> (f64, f64) {
    let pointer: &web_sys::MouseEvent = event.unchecked_ref();
    (f64::from(pointer.client_x()), f64::from(pointer.client_y()))
}

/// A press while picking: on what a region can be drawn on, perhaps the
/// beginning of one. The element keeps the pointer until it is lifted, even
/// past the frame's edge.
pub(super) fn pressed(ui: &Ui, event: &web_sys::Event) {
    let (x, y) = at(event);
    let element = ui.frame.with_value(|frame| {
        frame
            .as_ref()
            .and_then(|f| f.document.element_from_point(x as f32, y as f32))
    });
    let Some(element) = element.map(whole).filter(dom::drawable) else {
        return;
    };
    if let Ok(id) = js_sys::Reflect::get(event, &"pointerId".into())
        && let Some(id) = id.as_f64()
    {
        let _ = element.set_pointer_capture(id as i32);
    }
    ui.drawing.set_value(Some((element, (x, y))));
}

/// The pointer moved while picking: past a few pixels from a press on an
/// image, it draws a region of it; else what is under it is outlined.
pub(super) fn moved(ui: &Ui, event: &web_sys::Event) {
    let (x, y) = at(event);
    let drawing = ui.drawing.with_value(Clone::clone);
    let Some((element, (x0, y0))) = drawing else {
        ui.point(x, y);
        return;
    };
    if ui.drawn.with_untracked(Option::is_none) && (x - x0).abs() < DRAG && (y - y0).abs() < DRAG {
        return;
    }
    let content = ui.frame.with_value(|frame| {
        frame
            .as_ref()
            .map(|f| dom::content_rect(&f.window, &element))
    });
    if let Some(content) = content {
        let clip = |v: f64, low: f64, high: f64| v.clamp(low, high.max(low));
        let (x, y) = (
            clip(x, content.left, content.right),
            clip(y, content.top, content.bottom),
        );
        ui.drawn.set(Some(dom::Rect {
            left: x0.min(x),
            top: y0.min(y),
            right: x0.max(x),
            bottom: y0.max(y),
        }));
    }
}

/// The pointer was lifted while picking: a drawing ends, and its region is
/// taken. The click that follows takes nothing.
pub(super) fn released(ui: &Ui, event: &web_sys::Event) {
    let Some((element, from)) = ui.drawing.try_update_value(Option::take).flatten() else {
        return;
    };
    // Pressed and lifted with no drawing between: a click, which takes the
    // element.
    if ui.drawn.get_untracked().is_none() {
        return;
    }
    ui.drawn.set(None);
    ui.swallow.set_value(true);
    let region = ui.frame.with_value(|frame| {
        let f = frame.as_ref()?;
        dom::region_between(dom::content_rect(&f.window, &element), from, at(event))
    });
    match region {
        Some(region) => ui.take_region(&element, region),
        None => ui.stop_picking(),
    }
}

/// A click in the document while picking takes the element under it; on
/// touch, where nothing hovers, the click is the only pointing there is.
pub(super) fn clicked(ui: &Ui, event: &web_sys::Event) -> bool {
    // The click at the end of a drawing, which took its region already.
    if ui.swallow.get_value() {
        ui.swallow.set_value(false);
        event.prevent_default();
        return true;
    }
    if !ui.picking.get_untracked() {
        return false;
    }
    event.prevent_default();
    let pointer: &web_sys::MouseEvent = event.unchecked_ref();
    let (x, y) = (f64::from(pointer.client_x()), f64::from(pointer.client_y()));
    // What the keys climbed to stays the one to take, if the click is on it.
    let on_it = ui.candidate.with_value(|candidate| {
        candidate.as_ref().is_some_and(|element| {
            let rect = dom::rect_of(element);
            rect.left <= x && x <= rect.right && rect.top <= y && y <= rect.bottom
        })
    });
    if !on_it {
        ui.point(x, y);
    }
    ui.take();
    true
}
