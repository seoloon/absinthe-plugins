//! Pictorium: six icon libraries in one browser, written into the open file.

pub mod catalog;
pub mod code;
pub mod project;
pub mod view;

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::Path;

use absinthe_plugin_ui::Event;

use catalog::{Catalog, SETS};
use code::Format;
use view::State;

wit_bindgen::generate!({ world: "plugin-v2", path: "../../wit" });

use absinthe::plugin::host;

const ROOT: &str = "/project";

thread_local! {
    static CATALOG: Catalog = Catalog::load();
    static STATE: RefCell<State> = RefCell::default();
    /// Packages the user did not want installed, not asked again this session.
    static DECLINED: RefCell<HashSet<String>> = RefCell::default();
}

fn say(text: &str) {
    host::notify(&format!("Pictorium: {text}"));
}

fn copy(text: &str, done: &str) {
    match host::clipboard_write(text) {
        Ok(()) => say(done),
        Err(e) => say(&format!("{e:?}")),
    }
}

/// The format chosen, or the one the open file and its `package.json` call for.
fn format_of(chosen: Option<Format>, file: &str) -> Format {
    chosen.unwrap_or_else(|| {
        let package = project::package_of(Path::new(ROOT), file);
        project::format_for(file, package.as_ref().map(|p| &p.1))
    })
}

fn insert(icon: usize, chosen: Option<Format>, french: bool) {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    let Ok(Some(file)) = host::active_document() else {
        return say(t("open a file first, and put the cursor where the icon goes.", "ouvrez un fichier et placez le curseur là où va l’icône."));
    };
    let format = format_of(chosen, &file);
    let snippet = CATALOG.with(|c| code::snippet(&c.icons[icon], format));
    // Read before writing: the import's place is in the file as it is now.
    let text = snippet.import.as_ref().map(|_| host::document_text(&file));
    if let Err(e) = host::insert_text(&snippet.code) {
        return say(&format!("{e:?}"));
    }
    if let (Some((name, module)), Some(Ok(text))) = (&snippet.import, text) {
        let line = format!("import {{ {name} }} from \"{module}\"");
        match code::import(&text, &file, name, module) {
            Some(e) => {
                let edit = host::TextEdit { start_line: e.start.0, start_character: e.start.1, end_line: e.end.0, end_character: e.end.1, text: e.text };
                if let Err(e) = host::apply_edits(&file, &[edit]) {
                    say(&format!("{e:?}"));
                }
            }
            None if !text.contains(name.as_str()) => copy(&line, t("add a <script> to the file: the import is copied.", "ajoutez un <script> au fichier : l’import est copié.")),
            None => {}
        }
    }
    if let Some(package) = snippet.package {
        offer(&file, package, french);
    }
}

/// Asks to add `name` to the file's package when it is not there.
fn offer(file: &str, name: &str, french: bool) {
    let root = Path::new(ROOT);
    let Some((dir, package)) = project::package_of(root, file) else { return };
    if project::depends(&package, name) || DECLINED.with_borrow(|d| d.contains(name)) {
        return;
    }
    let (manager, args) = project::install(root, &dir, name);
    let command = format!("{manager} {}", args.join(" "));
    let question = if french { format!("{name} n’est pas installé. Lancer « {command} » dans un terminal ?") } else { format!("{name} is not installed. Run “{command}” in a terminal?") };
    let buttons = if french { ["Installer", "Pas maintenant"] } else { ["Install", "Not now"] };
    if !matches!(host::ask(&question, &buttons.map(String::from)), Ok(Some(0))) {
        DECLINED.with_borrow_mut(|d| d.insert(name.to_string()));
    } else if let Err(e) = host::open_terminal(manager, &args) {
        // Pasted in a shell, a folder's name could run something else: copied only when every part is plain.
        if args.iter().all(|a| project::plain(a)) {
            copy(&command, &format!("{e:?} — {}", if french { "la commande est copiée." } else { "the command is copied." }));
        } else {
            say(&format!("{e:?}"));
        }
    }
}

/// `true`: the panel changed.
fn act(event: &Event, french: bool) -> bool {
    let copied = if french { "copié." } else { "copied." };
    let state = STATE.with_borrow(Clone::clone);
    let (verb, value) = event.id.split_once(':').unwrap_or((event.id.as_str(), ""));
    // A right-click entry carries the icon in the element's id and the choice in `item`.
    if event.event == "menu" {
        let Ok(i) = value.parse::<usize>() else { return false };
        return on_icon(&event.item, i, &state, french, copied);
    }
    match (event.event.as_str(), verb) {
        ("change", "search") => {
            let query = event.values.get("search").cloned().unwrap_or_default();
            STATE.with_borrow_mut(|s| (s.query, s.pages) = (query, 1));
        }
        ("submit", "search") => {
            // Enter takes the best match.
            if let Some(i) = CATALOG.with(|c| c.search(&state.query, state.set).first().copied()) {
                STATE.with_borrow_mut(|s| s.selected = Some(i));
                insert(i, state.format, french);
            }
        }
        ("click", "set") => {
            let set = SETS.iter().position(|s| s.id == value);
            let _ = host::storage_set("set", set.map(|_| value));
            STATE.with_borrow_mut(|s| (s.set, s.pages) = (set, 1));
        }
        ("change", "format") => {
            let format = Format::of(&event.item);
            let _ = host::storage_set("format", format.map(Format::id));
            STATE.with_borrow_mut(|s| s.format = format);
        }
        ("click", "more") => STATE.with_borrow_mut(|s| s.pages += 1),
        ("click", "i") => {
            let Ok(i) = value.parse::<usize>() else { return false };
            // A second click on the chosen icon writes it.
            if state.selected == Some(i) {
                insert(i, state.format, french);
                return false;
            }
            STATE.with_borrow_mut(|s| s.selected = Some(i));
        }
        ("click", "insert" | "copy" | "svg" | "name") => {
            let Some(i) = state.selected else { return false };
            return on_icon(verb, i, &state, french, copied);
        }
        _ => return false,
    }
    true
}

fn on_icon(verb: &str, i: usize, state: &State, french: bool, copied: &str) -> bool {
    match verb {
        "insert" => insert(i, state.format, french),
        "copy" => {
            let file = host::active_document().ok().flatten().unwrap_or_default();
            let format = format_of(state.format, &file);
            let snippet = CATALOG.with(|c| code::snippet(&c.icons[i], format));
            let import = snippet.import.map(|(n, m)| format!("import {{ {n} }} from \"{m}\"\n\n")).unwrap_or_default();
            copy(&format!("{import}{}", snippet.code), copied);
        }
        "svg" => copy(&CATALOG.with(|c| c.icons[i].svg("currentColor", 24)), copied),
        "name" => copy(&CATALOG.with(|c| c.icons[i].name.clone()), copied),
        _ => {}
    }
    false
}

struct Pictorium;

impl Guest for Pictorium {
    fn activate() -> Result<(), String> {
        STATE.with_borrow_mut(|s| {
            s.pages = 1;
            s.set = host::storage_get("set").and_then(|id| SETS.iter().position(|set| set.id == id));
            s.format = host::storage_get("format").and_then(|id| Format::of(&id));
        });
        Ok(())
    }

    fn run_command(id: String, _args: String) -> Result<String, String> {
        Err(format!("unknown command {id}"))
    }

    fn on_event(_kind: String, _path: String) {}

    fn on_panel_message(_panel: String, message: String) -> Option<String> {
        let event = Event::parse(&message)?;
        let french = event.context.locale == "fr";
        // The IDE keeps what was typed: the grid follows it when the panel comes back.
        if event.event == "open" {
            STATE.with_borrow_mut(|s| s.query = event.values.get("search").cloned().unwrap_or_default());
        }
        let changed = event.event == "open" || act(&event, french);
        changed.then(|| CATALOG.with(|c| STATE.with_borrow(|s| view::render(c, s, french, event.context.dark))))
    }

    fn on_timer(_id: u32) {}
    fn on_process_output(_id: u32, _stderr: bool, _data: Vec<u8>) {}
    fn on_process_exit(_id: u32, _code: Option<i32>) {}
    fn on_socket_data(_id: u32, _data: Vec<u8>) {}
    fn on_socket_closed(_id: u32) {}
}

export!(Pictorium);
