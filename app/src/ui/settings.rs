//! Who is annotating, and how the app treats documents: whether their
//! scripts run, whether this browser keeps their annotations, and what the
//! export for an LLM asks of the model.
//!
//! Two menus in the bar, apart because they answer two questions: the
//! person is who you are, a name and an identifier that become each
//! annotation's `creator`, and between them the colour your annotations
//! are made in; the gear is everything else. Kept in
//! `localStorage`, so they last across visits in this browser and go
//! nowhere else. Every read and write may fail (private windows, storage
//! turned off), and failing only means the settings are not remembered.

use html_annotator::{Agent, Colour, llm};
use leptos::prelude::*;

use super::{Ui, colours, icons};

const NAME: &str = "html-annotator/name";
const IRI: &str = "html-annotator/iri";
const ID: &str = "html-annotator/id";
const SCRIPTS: &str = "html-annotator/run-scripts";
const AUTOSAVE: &str = "html-annotator/autosave";
const COLOUR: &str = "html-annotator/colour";
const INSTRUCTIONS: &str = "html-annotator/llm-instructions";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// "Your name". Empty leaves `creator` out, which the REC permits.
    pub name: String,
    /// An IRI the reader gives for themselves, such as an ORCID.
    pub iri: String,
    /// A `urn:uuid` made once per browser profile, the creator's `id` when no
    /// IRI is given: the REC says an Agent SHOULD have one.
    pub uuid: String,
    /// Let the page's scripts run, for tabsets and the like. Off by default:
    /// with scripts on, the page can reach this app.
    pub run_scripts: bool,
    /// Keep each document's annotations in this browser, by the hash of the
    /// document. On by default: losing an afternoon's comments to a closed
    /// tab is the worse surprise.
    pub autosave: bool,
    /// Your colour, which your annotations are made in: yellow at first.
    pub colour: Colour,
    /// What the export for an LLM asks of the model, in the reader's words
    /// and language. Empty for the default, in English.
    pub llm_instructions: String,
}

impl Settings {
    pub fn load() -> Settings {
        let mut settings = Settings {
            name: read(NAME).unwrap_or_default(),
            iri: read(IRI).unwrap_or_default(),
            uuid: read(ID).unwrap_or_default(),
            run_scripts: read(SCRIPTS).as_deref() == Some("true"),
            autosave: read(AUTOSAVE).as_deref() != Some("false"),
            colour: read(COLOUR)
                .and_then(|class| Colour::from_class(&class))
                .unwrap_or_default(),
            llm_instructions: read(INSTRUCTIONS).unwrap_or_default(),
        };
        if settings.uuid.is_empty() {
            settings.uuid = super::uuid();
            write(ID, &settings.uuid);
        }
        settings
    }

    fn store(&self) {
        write(NAME, &self.name);
        write(IRI, &self.iri);
        write(SCRIPTS, if self.run_scripts { "true" } else { "false" });
        write(AUTOSAVE, if self.autosave { "true" } else { "false" });
        write(COLOUR, &self.colour.class());
        // The default is not kept, so that a better one reaches those who
        // never changed it.
        if self.own_instructions() {
            write(INSTRUCTIONS, &self.llm_instructions);
        } else {
            remove(INSTRUCTIONS);
        }
    }

    /// The instructions the export for an LLM ends with: the reader's, or
    /// the default.
    pub fn instructions(&self) -> &str {
        if self.own_instructions() {
            &self.llm_instructions
        } else {
            llm::INSTRUCTIONS
        }
    }

    fn own_instructions(&self) -> bool {
        let own = self.llm_instructions.trim();
        !own.is_empty() && own != llm::INSTRUCTIONS
    }

    /// The `creator` of what is annotated now, or `None` without a name.
    pub fn creator(&self) -> Option<Agent> {
        let name = self.name.trim();
        (!name.is_empty()).then(|| Agent::person(self.id(), name.to_string()))
    }

    /// The reader's IRI if they gave a usable one, else the generated one.
    pub fn id(&self) -> String {
        iri(&self.iri).unwrap_or_else(|| self.uuid.clone())
    }
}

/// `text` as an IRI: an ORCID iD as `https://orcid.org/…`, anything else
/// only if it parses as an absolute URL.
pub fn iri(text: &str) -> Option<String> {
    let text = text.trim();
    let orcid = text.len() == 19
        && text.char_indices().all(|(i, c)| match i {
            4 | 9 | 14 => c == '-',
            18 => c.is_ascii_digit() || c == 'X',
            _ => c.is_ascii_digit(),
        });
    if orcid {
        return Some(format!("https://orcid.org/{text}"));
    }
    web_sys::Url::new(text).ok().map(|_| text.to_string())
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub(super) fn read(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

pub(super) fn write(key: &str, value: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(key, value);
    }
}

pub(super) fn remove(key: &str) {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(key);
    }
}

/// Change the settings and keep them.
pub(super) fn update(ui: Ui, change: impl Fn(&mut Settings)) {
    ui.settings.update(|settings| {
        change(settings);
        settings.store();
    });
}

/// Who you are, behind a person: the name and the identifier that become
/// the `creator` of what you annotate. Its tooltip says the name.
#[component]
pub fn IdentityMenu() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let who = move || {
        ui.settings.with(|s| {
            let name = s.name.trim();
            if name.is_empty() {
                "Anonymous".to_string()
            } else {
                name.to_string()
            }
        })
    };
    view! {
        <details class="menu identity">
            <summary class="icon-button" aria-label="Who you are" title=who>
                <icons::Person />
            </summary>
            <div class="panel">
                <label>
                    "Your name"
                    <input
                        type="text"
                        name="name"
                        autocomplete="name"
                        prop:value=move || ui.settings.with(|s| s.name.clone())
                        on:change=move |ev| {
                            let value = event_target_value(&ev);
                            update(ui, move |s| s.name = value.clone());
                        }
                    />
                </label>
                <p class="hint">"Left empty, your annotations carry no creator."</p>
                <div class="field">
                    "Your colour"
                    <colours::Picker
                        current=Signal::derive(move || ui.settings.with(|s| s.colour))
                        pick=move |colour| update(ui, move |s| s.colour = colour)
                    />
                </div>
                <p class="hint">
                    "Your annotations are made in it. How dark it shows says how many overlap."
                </p>
                <label>
                    "Your identifier"
                    <input
                        type="text"
                        name="iri"
                        placeholder=move || ui.settings.with(|s| s.uuid.clone())
                        prop:value=move || ui.settings.with(|s| s.iri.clone())
                        on:change=move |ev| {
                            let value = event_target_value(&ev);
                            update(ui, move |s| s.iri = value.clone());
                        }
                    />
                </label>
                <p class="hint">
                    {move || {
                        ui.settings
                            .with(|s| {
                                if s.iri.trim().is_empty() {
                                    "An ORCID iD or any IRI. Without one, the id above, made for this browser."
                                        .to_string()
                                } else if iri(&s.iri).is_some() {
                                    format!("Annotations name you as {}.", s.id())
                                } else {
                                    "Not an IRI; the id made for this browser is used instead."
                                        .to_string()
                                }
                            })
                    }}
                </p>
            </div>
        </details>
    }
}

/// How the app treats documents, behind a gear: whether their scripts run,
/// whether this browser keeps their annotations, and the instructions of the
/// export for an LLM.
#[component]
pub fn SettingsMenu() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <details class="menu settings">
            <summary class="icon-button" aria-label="Settings" title="Settings">
                <icons::Gear />
            </summary>
            <div class="panel">
                <label class="check">
                    <input
                        type="checkbox"
                        name="scripts"
                        prop:checked=move || ui.settings.with(|s| s.run_scripts)
                        on:change=move |ev| {
                            let checked = event_target_checked(&ev);
                            update(ui, move |s| s.run_scripts = checked);
                        }
                    />
                    "Run the page's scripts"
                </label>
                <p class="hint warn">
                    "For tabsets and other interactive parts. Only for files you trust: "
                    "with scripts on, the page can reach this app."
                </p>
                <label class="check">
                    <input
                        type="checkbox"
                        name="autosave"
                        prop:checked=move || ui.settings.with(|s| s.autosave)
                        on:change=move |ev| {
                            let checked = event_target_checked(&ev);
                            update(ui, move |s| s.autosave = checked);
                        }
                    />
                    "Remember annotations in this browser"
                </label>
                <p class="hint">
                    "Kept for each document, in this browser only. Export to keep or share them."
                </p>
                <button on:click=move |_| ui.forget()>"Forget this document's annotations"</button>
                <label>
                    "Instructions for an LLM"
                    <textarea
                        name="llm-instructions"
                        rows="8"
                        spellcheck="true"
                        prop:value=move || ui.settings.with(|s| s.instructions().to_string())
                        on:change=move |ev| {
                            let value = event_target_value(&ev);
                            update(ui, move |s| s.llm_instructions = value.clone());
                        }
                    ></textarea>
                </label>
                <p class="hint">
                    "What the export for an LLM asks of the model, in your words and your language. "
                    "The document, its threads and the replies to fill in go around them as they are."
                </p>
                <button
                    disabled=move || ui.settings.with(|s| !s.own_instructions())
                    on:click=move |_| update(ui, |s| s.llm_instructions.clear())
                >
                    "Restore the default instructions"
                </button>
            </div>
        </details>
    }
}
