//! The icons of the bar's controls, drawn here as SVG in one style: 20
//! units square, outlined in the colour of the text with a stroke of 1.5,
//! rounded at the ends and corners (`.icon` in the stylesheet). They are
//! hidden from assistive technology, which reads the label of the control
//! instead.

use leptos::prelude::*;

/// An eight-toothed gear around its axle, centred in the square.
const GEAR: &str = "M8.42 4.11L8.71 1.85A8.25 8.25 0 0 1 11.29 1.85L11.58 4.11\
A6.1 6.1 0 0 1 13.05 4.72L14.85 3.33A8.25 8.25 0 0 1 16.67 5.15L15.28 6.95\
A6.1 6.1 0 0 1 15.89 8.42L18.15 8.71A8.25 8.25 0 0 1 18.15 11.29L15.89 11.58\
A6.1 6.1 0 0 1 15.28 13.05L16.67 14.85A8.25 8.25 0 0 1 14.85 16.67L13.05 15.28\
A6.1 6.1 0 0 1 11.58 15.89L11.29 18.15A8.25 8.25 0 0 1 8.71 18.15L8.42 15.89\
A6.1 6.1 0 0 1 6.95 15.28L5.15 16.67A8.25 8.25 0 0 1 3.33 14.85L4.72 13.05\
A6.1 6.1 0 0 1 4.11 11.58L1.85 11.29A8.25 8.25 0 0 1 1.85 8.71L4.11 8.42\
A6.1 6.1 0 0 1 4.72 6.95L3.33 5.15A8.25 8.25 0 0 1 5.15 3.33L6.95 4.72\
A6.1 6.1 0 0 1 8.42 4.11Z";

/// The sidebar: a window with a panel along its right edge, filled while
/// the sidebar shows, as editors draw their side bars. On the right, where
/// the sidebar is.
#[component]
pub fn Panel(#[prop(into)] shown: Signal<bool>) -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path
                class="fill"
                d="M12.25 3.75h2.75a2.25 2.25 0 0 1 2.25 2.25v8a2.25 2.25 0 0 1 -2.25 2.25h-2.75z"
                visibility=move || if shown.get() { "visible" } else { "hidden" }
            />
            <rect x="2.75" y="3.75" width="14.5" height="12.5" rx="2.25" />
            <path d="M12.25 3.75v12.5" />
        </svg>
    }
}

/// The settings: a gear.
#[component]
pub fn Gear() -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path d=GEAR />
            <circle cx="10" cy="10" r="2.5" />
        </svg>
    }
}

/// Who annotates: a person, head and shoulders.
#[component]
pub fn Person() -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <circle cx="10" cy="6.75" r="3.25" />
            <path d="M3.75 17.25c0-3.5 2.8-6 6.25-6s6.25 2.5 6.25 6" />
        </svg>
    }
}

/// Open, or add: a plus.
#[component]
pub fn Plus() -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path d="M10 4.25v11.5M4.25 10h11.5" />
        </svg>
    }
}

/// Undo: an arrow that turns back over to the left, as editors draw it.
#[component]
pub fn Undo() -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path d="M3 5.5v5h5" />
            <path d="M17.1 14.5a7.5 7.5 0 0 0-12.8-5.3L3 10.5" />
        </svg>
    }
}

/// Redo: the same arrow, turning over to the right.
#[component]
pub fn Redo() -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path d="M17 5.5v5h-5" />
            <path d="M2.9 14.5a7.5 7.5 0 0 1 12.8-5.3L17 10.5" />
        </svg>
    }
}

/// Comment: a speech bubble, its tail at the lower left, with three dots
/// in it, as chat has them.
#[component]
pub fn Comment() -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path d="M4.75 4.25h10.5a1.75 1.75 0 0 1 1.75 1.75v6.5a1.75 1.75 0 0 1-1.75 1.75H9.5l-3.25 2.75v-2.75H4.75A1.75 1.75 0 0 1 3 12.5V6a1.75 1.75 0 0 1 1.75-1.75z" />
            // Dots: strokes of no length, rounded.
            <path d="M7 9.25h.01M10 9.25h.01M13 9.25h.01" stroke-width="2" />
        </svg>
    }
}

/// Highlight: a highlighter, its chisel tip down to the left, over the
/// line it draws.
#[component]
pub fn Highlighter() -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path d="M12.94 2.94l3.12 3.12-5.66 5.65-2.55 1-1.55-1.56 1-2.55z" />
            <path d="M7.29 8.6l3.11 3.11" />
            <path d="M3.25 16.25h13.5" />
        </svg>
    }
}

/// Pick an element: a pointer over a dashed box, as the browsers' own
/// *Pick an element* is drawn.
#[component]
pub fn Pick() -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path d="M14.25 8V4.75a1.5 1.5 0 0 0-1.5-1.5h-8a1.5 1.5 0 0 0-1.5 1.5v8a1.5 1.5 0 0 0 1.5 1.5H8" stroke-dasharray="2 2.25" />
            <path d="M9.5 9.5l7.75 3-3.25 1.5-1.5 3.25z" />
        </svg>
    }
}

/// Export: an arrow down into a tray.
#[component]
pub fn Download() -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 20 20" aria-hidden="true">
            <path d="M10 3.25v9.5" />
            <path d="M6.25 9l3.75 3.75 3.75-3.75" />
            <path d="M3.75 12.75v2.5a1.75 1.75 0 0 0 1.75 1.75h9a1.75 1.75 0 0 0 1.75-1.75v-2.5" />
        </svg>
    }
}
