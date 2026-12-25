//! The project panel the language plugins share: their commands a click away, and the project's own files (modules,
//! solutions, manifests). Each plugin gives its [`Config`] as `crate::CONFIG`.

wit_bindgen::generate!({ world: "plugin-v2", path: "../../wit" });

use std::path::Path;

use absinthe::plugin::host;
use absinthe_plugin_ui::{button, div, entry, icon, rich, span, view, Event, Node, Style, Styled};

pub struct Action {
    pub id: &'static str,
    pub en: &'static str,
    pub fr: &'static str,
    pub icon: &'static str,
    /// The program, then its arguments; run in a terminal at the project's root.
    pub argv: &'static [&'static str],
}

pub struct Config {
    pub actions: &'static [Action],
    /// What installs or updates the language's tools.
    pub tools: &'static [Action],
    /// The project's files: a whole name, or an extension with its dot.
    pub markers: &'static [&'static str],
}

const ROOT: &str = "/project";
const PANEL: &str = "project";
const SKIP: [&str; 9] = ["node_modules", ".git", "target", "build", "bin", "obj", ".build", "zig-cache", ".venv"];
const MOST_FILES: usize = 100;

fn is_marker(name: &str, markers: &[&str]) -> bool {
    markers.iter().any(|m| if m.starts_with('.') { name.ends_with(m) } else { name == *m })
}

/// The marker files under `root`, at most 4 folders down, relative to it.
fn files(root: &Path, markers: &[&str]) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, depth: usize, markers: &[&str], out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            if out.len() >= MOST_FILES {
                return;
            }
            let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                if depth > 0 && !SKIP.contains(&name.as_str()) {
                    walk(root, &path, depth - 1, markers, out);
                }
            } else if is_marker(&name, markers) {
                if let Ok(rel) = path.strip_prefix(root) {
                    out.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, 4, markers, &mut out);
    out.sort();
    out
}

fn section(title: &str) -> Node {
    div().h(26.).flex_row().flex_none().items_center().px(8.).text_size(11.).font_semibold().text_color("muted").child(rich([span(title)])).into()
}

fn line(id: String, name: &str, color: &str, label: &str, tooltip: String) -> absinthe_plugin_ui::Div {
    div()
        .id(id)
        .h(26.)
        .flex_row()
        .flex_none()
        .items_center()
        .gap(8.)
        .px(8.)
        .rounded(6.)
        .cursor_pointer()
        .hover(|s| s.bg("hover"))
        .on_click()
        .tooltip(tooltip)
        .child(icon(name).color(color))
        .child(div().flex_1().min_w(0.).truncate().text_size(12.5).child(rich([span(label)])))
}

/// The command line in a tooltip, cut: some are a whole script.
fn shown(argv: &[&str]) -> String {
    let line = argv.join(" ");
    match line.char_indices().nth(80) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line,
    }
}

fn render(config: &Config, found: &[String], fr: bool) -> String {
    let word = |en: &'static str, french: &'static str| if fr { french } else { en };
    let command = |a: &Action| -> Node { line(format!("run:{}", a.id), a.icon, "accent", if fr { a.fr } else { a.en }, shown(a.argv)).into() };
    let mut items = vec![section(word("COMMANDS", "COMMANDES"))];
    items.extend(config.actions.iter().map(command));
    if !found.is_empty() {
        items.push(section(word("PROJECT FILES", "FICHIERS DU PROJET")));
        items.extend(found.iter().map(|f| -> Node {
            line(format!("file:{f}"), "file-text", "muted", f, f.clone())
                .context([
                    entry("open", word("Open", "Ouvrir")).icon("file-text"),
                    entry("reveal", word("Reveal in the IDE explorer", "Afficher dans l’explorateur de l’IDE")).icon("list-tree"),
                    entry("copy", word("Copy relative path", "Copier le chemin relatif")).icon("copy"),
                ])
                .into()
        }));
    }
    if !config.tools.is_empty() {
        items.push(section(word("TOOLS", "OUTILS")));
        items.extend(config.tools.iter().map(command));
    }
    let body: Node = div().id("panel").flex_col().flex_1().px(8.).children(items).into();
    let mut view = view([body]).header([button("refresh", "").icon("refresh").ghost().tooltip(word("Refresh", "Actualiser"))]);
    view.style = Some(Style::default().p(0.).gap(0.));
    view.to_json()
}

fn act(config: &Config, event: &Event) {
    let report = |r: Result<(), host::Error>| {
        if let Err(e) = r {
            host::notify(&format!("{e:?}"));
        }
    };
    if let Some(id) = event.id.strip_prefix("run:") {
        if let Some(a) = config.actions.iter().chain(config.tools).find(|a| a.id == id) {
            let args: Vec<String> = a.argv[1..].iter().map(|s| s.to_string()).collect();
            report(host::open_terminal(a.argv[0], &args));
        }
    } else if let Some(file) = event.id.strip_prefix("file:") {
        match if event.event == "click" { "open" } else { event.item.as_str() } {
            "open" => report(host::open_file(file, 0, 0)),
            "reveal" => report(host::reveal(file, false)),
            "copy" => report(host::clipboard_write(file)),
            _ => {}
        }
    }
}

/// Set once the panel was opened, to the IDE's language: a reload has no event to say it.
const SHOWN: &str = "shown";

struct Project;

impl Guest for Project {
    fn activate() -> Result<(), String> {
        Ok(())
    }
    fn run_command(id: String, _args: String) -> Result<String, String> {
        Err(format!("unknown command {id}"))
    }
    fn on_event(kind: String, _path: String) {
        if kind == "files-changed" && host::storage_get(SHOWN).is_some() {
            host::set_timer(1, 500, false);
        }
    }
    fn on_panel_message(_panel: String, message: String) -> Option<String> {
        let event = Event::parse(&message)?;
        match event.event.as_str() {
            "open" => {}
            "click" if event.id == "refresh" => {}
            "click" | "menu" => {
                act(&crate::CONFIG, &event);
                return None;
            }
            _ => return None,
        }
        let _ = host::storage_set(SHOWN, Some(&event.context.locale));
        Some(render(&crate::CONFIG, &files(Path::new(ROOT), crate::CONFIG.markers), event.context.locale == "fr"))
    }
    fn on_timer(_id: u32) {
        if let Some(locale) = host::storage_get(SHOWN) {
            host::post_to_panel(PANEL, &render(&crate::CONFIG, &files(Path::new(ROOT), crate::CONFIG.markers), locale == "fr"));
        }
    }
    fn on_process_output(_id: u32, _stderr: bool, _data: Vec<u8>) {}
    fn on_process_exit(_id: u32, _code: Option<i32>) {}
    fn on_socket_data(_id: u32, _data: Vec<u8>) {}
    fn on_socket_closed(_id: u32) {}
}

export!(Project);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_projects_files_are_found_and_shown() {
        let dir = tempfile::tempdir().unwrap();
        for f in ["go.mod", "svc/go.mod", "svc/app.csproj", "node_modules/x/go.mod", "readme.md"] {
            let p = dir.path().join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "").unwrap();
        }
        assert_eq!(files(dir.path(), &["go.mod", ".csproj"]), ["go.mod", "svc/app.csproj", "svc/go.mod"]);
        let shown = render(&crate::CONFIG, &["go.mod".into()], true);
        assert!(shown.contains("file:go.mod") && shown.contains("COMMANDES"));
        assert!(crate::CONFIG.actions.iter().chain(crate::CONFIG.tools).all(|a| !a.argv.is_empty() && !a.argv.iter().any(|s| s.contains("${"))));
    }
}
