//! Colours: yours, chosen under who you are, between your name and your
//! identifier, which annotations are made in, as they are made by you; and
//! an annotation's own, changed in its editor. Four are named, a square
//! tetrad, and any hue besides (`html_annotator::colour`); how dark a colour
//! shows says how many annotations overlap, which is why a reader picks no
//! more than a hue.

use html_annotator::Colour;
use leptos::prelude::*;

/// A colour as a swatch shows it: its first shade, over white.
pub fn swatch(colour: Colour) -> String {
    let [r, g, b] = colour.shades()[0]
        .over_white()
        .map(|channel| (channel * 255.0).round() as u8);
    format!("rgb({r} {g} {b})")
}

/// Every hue round the wheel, for the track of the hue slider.
fn rainbow() -> String {
    let stops: Vec<String> = (0..=360)
        .step_by(15)
        .map(|hue| swatch(Colour::from_hue(hue)))
        .collect();
    format!("linear-gradient(to right, {})", stops.join(", "))
}

/// The four named colours as swatches, and a slider for any hue, which
/// picks as it moves.
#[component]
pub fn Picker(
    #[prop(into)] current: Signal<Colour>,
    #[prop(into)] pick: Callback<Colour>,
) -> impl IntoView {
    let swatches = Colour::NAMED
        .iter()
        .map(|&(name, colour)| {
            let label = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
            view! {
                <button
                    class="swatch"
                    aria-label=label.clone()
                    title=label
                    aria-pressed=move || if current.get() == colour { "true" } else { "false" }
                    style=format!("background: {}", swatch(colour))
                    on:click=move |_| pick.run(colour)
                ></button>
            }
        })
        .collect_view();
    let hue = move |ev: leptos::ev::Event| {
        if let Ok(degrees) = event_target_value(&ev).parse::<i64>() {
            pick.run(Colour::from_hue(degrees));
        }
    };
    view! {
        <span class="colours" role="group" aria-label="Colour">
            {swatches}
            <input
                type="range"
                class="hue"
                aria-label="Hue"
                title="Any hue"
                min="0"
                max="359"
                step="1"
                prop:value=move || current.get().hue().to_string()
                style=format!("background: {}", rainbow())
                on:input=hue
            />
        </span>
    }
}
