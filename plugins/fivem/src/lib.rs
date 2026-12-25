//! FiveM in the left column: the project's resources, checked as the files change, and the server.

wit_bindgen::generate!({ world: "plugin-v2", path: "../../wit" });

mod resources;

use std::cell::RefCell;
use std::path::Path;

use absinthe::plugin::host;
use absinthe_plugin_ui::{button, div, entry, icon, log, menu, rich, span, view, Div, Event, Node, Style, Styled};
use resources::Resource;
use serde_json::Value;

const ROOT: &str = "/project";
const PANEL: &str = "resources";
const CONSOLE: usize = 500;
/// Timers: read the resources again, show the console's new lines.
const SCAN: u32 = 1;
const FLUSH: u32 = 2;

#[derive(Default)]
struct State {
    server: Option<u32>,
    console: Vec<String>,
    /// A line still being written by the server.
    partial: String,
    flushing: bool,
    /// The resource whose problems are unfolded.
    unfolded: Option<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// The IDE's language and the project's name, kept: timers and events say neither.
fn context() -> (bool, String) {
    let kept = host::storage_get("context").unwrap_or_default();
    let (locale, project) = kept.split_once('\n').unwrap_or((&kept, "project"));
    (locale == "fr", project.to_string())
}

fn word(en: &'static str, fr_word: &'static str) -> &'static str {
    if context().0 { fr_word } else { en }
}

fn say(r: Result<(), host::Error>) {
    if let Err(e) = r {
        host::notify(&format!("FiveM: {e:?}"));
    }
}

fn row(id: String) -> Div {
    div().id(id).h(26.).flex_row().flex_none().items_center().gap(8.).px(8.).rounded(6.).cursor_pointer().hover(|s| s.bg("hover")).on_click()
}

fn label(text: &str) -> Div {
    div().flex_1().min_w(0.).truncate().text_size(12.5).child(rich([span(text)]))
}

fn render(found: &[Resource], state: &State, fr: bool, project: &str) -> String {
    let t = |en: &'static str, french: &'static str| if fr { french } else { en };
    let running = state.server.is_some();
    let server: Node = div()
        .flex_row()
        .flex_none()
        .items_center()
        .gap(8.)
        .px(8.)
        .child(icon("server").color(if running { "success" } else { "muted" }))
        .child(label(if running { t("Server running", "Serveur lancé") } else { t("Server stopped", "Serveur arrêté") }))
        .child(if running { button("stop", t("Stop", "Arrêter")).icon("player-pause").danger() } else { button("start", t("Start", "Démarrer")).icon("player-play").primary() })
        .into();
    let mut rows: Vec<Node> = Vec::new();
    for r in found {
        let name = resources::name(r, project);
        let (mark, color) = if r.issues.is_empty() { ("package", "muted") } else { ("alert-triangle", "warning") };
        let mut entries = vec![
            entry("open", t("Open the manifest", "Ouvrir le manifeste")).icon("file-text"),
            entry("reveal", t("Reveal in the IDE explorer", "Afficher dans l’explorateur de l’IDE")).icon("list-tree"),
            entry("system", t("Reveal in the file manager", "Afficher dans le gestionnaire de fichiers")).icon("folder-open"),
            entry("copy", t("Copy “ensure …”", "Copier « ensure … »")).icon("copy"),
            absinthe_plugin_ui::separator_entry(),
            entry("restart", t("Start or restart (ensure)", "Démarrer / redémarrer (ensure)")).icon("refresh"),
            entry("halt", t("Stop on the server", "Arrêter la ressource (stop)")).icon("player-pause"),
        ];
        entries.retain(|e| !r.path.is_empty() || e.id != "reveal");
        let mut line = row(format!("res:{}", r.path)).tooltip(if r.path.is_empty() { r.manifest.clone() } else { r.path.clone() }).context(entries).child(icon(mark).color(color)).child(label(name));
        if !r.issues.is_empty() {
            line = line.child(div().flex_none().text_size(11.5).text_color("warning").child(rich([span(r.issues.len().to_string())])));
        }
        rows.push(line.into());
        if state.unfolded.as_deref() == Some(r.path.as_str()) {
            for (i, issue) in r.issues.iter().enumerate() {
                let text = if fr { &issue.fr } else { &issue.en };
                rows.push(row(format!("issue:{i}:{}", r.path)).px(30.).tooltip(format!("{text} ({}:{})", r.manifest, issue.line + 1)).child(label(text).text_color("muted")).into());
            }
        }
    }
    if found.is_empty() {
        rows.push(div().px(8.).text_size(12.5).text_color("muted").child(rich([span(t("No resource (fxmanifest.lua) in this project.", "Aucune ressource (fxmanifest.lua) dans ce projet."))])).into());
    }
    let mut list = div().id("list").flex_col().px(8.).children(rows);
    let console = !state.console.is_empty();
    list = if console { list.max_h(260.).overflow_scroll().flex_none() } else { list.flex_1() };
    let mut items = vec![server, list.into()];
    if console {
        items.push(log("console", state.console.iter().map(String::as_str)).fill());
    }
    let mut view = view(items).header([
        button("create", "").icon("plus").ghost().tooltip(t("New resource", "Nouvelle ressource")),
        button("refresh", "").icon("refresh").ghost().tooltip(t("Check again", "Vérifier à nouveau")),
        menu(
            "options",
            button("options-button", "").icon("dots").ghost().tooltip(t("Server options", "Options du serveur")),
            [
                entry("fxserver", t("Choose FXServer…", "Choisir FXServer…")).icon("server"),
                entry("password", t("Set the RCON password…", "Définir le mot de passe RCON…")).icon("key"),
                entry("clear", t("Clear the console", "Vider la console")).icon("trash"),
            ],
        ),
    ]);
    view.style = Some(Style::default().p(0.).gap(6.));
    view.to_json()
}

fn found() -> Vec<Resource> {
    resources::scan(Path::new(ROOT))
}

fn drawn(found: &[Resource]) -> String {
    let (fr, project) = context();
    STATE.with_borrow(|s| render(found, s, fr, &project))
}

fn post() {
    host::post_to_panel(PANEL, &drawn(&found()));
}

/// The resources read again: their problems to « Problèmes », their number to the icon.
fn check() -> Vec<Resource> {
    let found = found();
    let fr = context().0;
    say(host::clear_diagnostics());
    for r in found.iter().filter(|r| !r.issues.is_empty()) {
        let list: Vec<host::Diagnostic> = r
            .issues
            .iter()
            .map(|i| host::Diagnostic { start_line: i.line, start_character: 0, end_line: i.line, end_character: 200, severity: host::Severity::Warning, message: if fr { i.fr.clone() } else { i.en.clone() }, code: None })
            .collect();
        say(host::publish_diagnostics(&r.manifest, &list));
    }
    host::set_badge(PANEL, found.iter().map(|r| r.issues.len() as u32).sum());
    found
}

fn password(ask: bool) -> Option<String> {
    let kept = host::secret_get("rcon").ok().flatten().filter(|p| !p.is_empty());
    if kept.is_some() && !ask {
        return kept;
    }
    let typed = host::prompt(word("RCON password (rcon_password in server.cfg)", "Mot de passe RCON (rcon_password dans server.cfg)"), "", "")?;
    say(host::secret_set("rcon", Some(&typed)));
    Some(typed)
}

/// `command` to the server: its console when this panel started it, its remote console otherwise.
fn send(command: &str) {
    if let Some(id) = STATE.with_borrow(|s| s.server) {
        return say(host::write_stdin(id, format!("{command}\n").as_bytes()));
    }
    let Some(password) = password(false) else { return };
    let port = host::setting_get("rcon-port").and_then(|p| p.trim().parse().ok()).unwrap_or(30120);
    match host::connect(host::Protocol::Udp, "127.0.0.1", port) {
        Ok(socket) => say(host::send(socket, &resources::rcon(&password, command))),
        Err(e) => say(Err(e)),
    }
}

fn choose_server() -> Option<String> {
    let path = host::pick_program(word("Choose FXServer", "Choisir FXServer"))?;
    say(host::storage_set("fxserver", Some(&path)));
    Some(path)
}

/// `server.cfg`: the setting's, else the first at most two folders down.
fn config() -> Option<String> {
    if let Some(set) = host::setting_get("server-cfg").filter(|s| !s.is_empty()) {
        return Some(set.replace('\\', "/"));
    }
    let root = Path::new(ROOT);
    ["", "server-data", "txData"].iter().map(|d| if d.is_empty() { "server.cfg".to_string() } else { format!("{d}/server.cfg") }).find(|p| root.join(p).is_file())
}

fn start() {
    let Some(cfg) = config() else {
        return host::notify(word("FiveM: no server.cfg found. Set its path in the plugin's settings.", "FiveM : aucun server.cfg trouvé. Indiquez son chemin dans les réglages de l’extension."));
    };
    let Some(exe) = host::storage_get("fxserver").or_else(choose_server) else { return };
    let (dir, file) = cfg.rsplit_once('/').map_or((None, cfg.as_str()), |(d, f)| (Some(d), f));
    match host::spawn(&exe, &["+exec".to_string(), file.to_string()], dir, &[]) {
        Ok(id) => {
            STATE.with_borrow_mut(|s| {
                s.server = Some(id);
                s.console = vec![format!("> FXServer +exec {file}")];
                s.partial.clear();
            });
            say(host::set_status("server", word("FiveM: running", "FiveM : lancé"), None, Some("seoloon.fivem.open")));
        }
        Err(e) => say(Err(e)),
    }
}

fn create() {
    let title = word("Name of the new resource", "Nom de la nouvelle ressource");
    let Some(typed) = host::prompt(title, "my-resource", "") else { return };
    let Some(name) = resources::safe_name(&typed) else {
        return host::notify(word("FiveM: letters, numbers, dashes or underscores only.", "FiveM : lettres, chiffres, tirets et soulignés seulement."));
    };
    let dir = format!("resources/[local]/{name}");
    if Path::new(ROOT).join(&dir).exists() {
        return host::notify(word("FiveM: this resource already exists.", "FiveM : cette ressource existe déjà."));
    }
    for (file, text) in resources::TEMPLATE {
        if let Err(e) = host::write_file(&format!("{dir}/{file}"), text.as_bytes()) {
            return say(Err(e));
        }
    }
    say(host::open_file(&format!("{dir}/client/main.lua"), 0, 0));
}

/// A click or a menu entry; `true`: the panel changed.
fn act(event: &Event, found: &[Resource], project: &str) -> bool {
    let choice = if event.event == "menu" { event.item.as_str() } else { "" };
    if event.id == "options" {
        match choice {
            "fxserver" => drop(choose_server()),
            "password" => drop(password(true)),
            "clear" => {
                STATE.with_borrow_mut(|s| s.console.clear());
                return true;
            }
            _ => {}
        }
        return false;
    }
    match event.id.as_str() {
        "refresh" => return true,
        "create" => create(),
        "start" => start(),
        "stop" => {
            if let Some(id) = STATE.with_borrow(|s| s.server) {
                say(host::kill(id));
            }
        }
        id => {
            if let Some((i, path)) = id.strip_prefix("issue:").and_then(|s| s.split_once(':')) {
                let at = found.iter().find(|r| r.path == path).and_then(|r| Some((r, r.issues.get(i.parse::<usize>().ok()?)?)));
                if let Some((r, issue)) = at {
                    say(host::open_file(&r.manifest, issue.line, 0));
                }
                return false;
            }
            let Some(r) = id.strip_prefix("res:").and_then(|p| found.iter().find(|r| r.path == p)) else { return false };
            let name = resources::name(r, project);
            match choice {
                "" if !r.issues.is_empty() => {
                    STATE.with_borrow_mut(|s| s.unfolded = (s.unfolded.as_deref() != Some(r.path.as_str())).then(|| r.path.clone()));
                    return true;
                }
                "" | "open" => say(host::open_file(&r.manifest, 0, 0)),
                "reveal" => say(host::reveal(&r.path, false)),
                "system" => say(host::reveal(if r.path.is_empty() { &r.manifest } else { &r.path }, true)),
                "copy" => say(host::clipboard_write(&format!("ensure {name}"))),
                // `ensure` starts a resource, or restarts it when it runs; `refresh` first for a new one.
                "restart" => {
                    send("refresh");
                    send(&format!("ensure {name}"));
                }
                "halt" => send(&format!("stop {name}")),
                _ => {}
            }
        }
    }
    matches!(event.id.as_str(), "start")
}

/// The command `check-resource`: the problems of the resource the active file is in.
fn report(file: &str) -> Result<String, String> {
    let fr = context().0;
    let found = found();
    let r = found
        .iter()
        .filter(|r| r.path.is_empty() || file.starts_with(&format!("{}/", r.path)))
        .max_by_key(|r| r.path.len())
        .ok_or_else(|| word("Open a file of a FiveM resource first.", "Ouvrez d’abord un fichier d’une ressource FiveM.").to_string())?;
    if r.issues.is_empty() {
        return Ok(format!("{}: OK", r.manifest));
    }
    Ok(r.issues.iter().map(|i| format!("{}:{} — {}", r.manifest, i.line + 1, if fr { &i.fr } else { &i.en })).collect::<Vec<_>>().join("\n"))
}

fn flush_soon(s: &mut State) {
    if !s.flushing {
        s.flushing = true;
        host::set_timer(FLUSH, 200, false);
    }
}

struct FiveM;

impl Guest for FiveM {
    fn activate() -> Result<(), String> {
        Ok(())
    }

    fn run_command(id: String, args: String) -> Result<String, String> {
        match id.as_str() {
            "check-resource" => {
                let value: Value = serde_json::from_str(&args).unwrap_or(Value::Null);
                report(value.get("file").and_then(Value::as_str).unwrap_or(""))
            }
            other => Err(format!("unknown command {other}")),
        }
    }

    fn on_event(kind: String, _path: String) {
        if kind == "files-changed" || kind == "project-opened" {
            host::set_timer(SCAN, 500, false);
        }
    }

    fn on_panel_message(_panel: String, message: String) -> Option<String> {
        let event = Event::parse(&message)?;
        let _ = host::storage_set("context", Some(&format!("{}\n{}", event.context.locale, event.context.project)));
        match event.event.as_str() {
            "open" => Some(drawn(&check())),
            "click" | "menu" => {
                let found = found();
                act(&event, &found, &event.context.project).then(|| drawn(&check()))
            }
            _ => None,
        }
    }

    fn on_timer(id: u32) {
        if id == FLUSH {
            STATE.with_borrow_mut(|s| s.flushing = false);
            return post();
        }
        let found = check();
        host::post_to_panel(PANEL, &drawn(&found));
    }

    fn on_process_output(_id: u32, _stderr: bool, data: Vec<u8>) {
        STATE.with_borrow_mut(|s| {
            s.partial.push_str(&String::from_utf8_lossy(&data));
            while let Some(end) = s.partial.find('\n') {
                let line: String = s.partial.drain(..=end).collect();
                s.console.push(resources::plain(line.trim_end_matches('\n')));
            }
            let extra = s.console.len().saturating_sub(CONSOLE);
            s.console.drain(..extra);
            if s.partial.len() > 8000 {
                s.partial.clear();
            }
            flush_soon(s);
        });
    }

    fn on_process_exit(id: u32, code: Option<i32>) {
        STATE.with_borrow_mut(|s| {
            if s.server == Some(id) {
                s.server = None;
                s.console.push(format!("> {} ({})", word("Server stopped", "Serveur arrêté"), code.map_or_else(|| "-".into(), |c| c.to_string())));
            }
        });
        say(host::clear_status("server"));
        post();
    }

    fn on_socket_data(id: u32, data: Vec<u8>) {
        // The remote console's answer: `\xff\xff\xff\xffprint …`.
        let text = String::from_utf8_lossy(data.get(4..).unwrap_or_default()).into_owned();
        let text = resources::plain(text.strip_prefix("print ").unwrap_or(&text).trim());
        if !text.is_empty() {
            host::notify(&format!("FiveM: {text}"));
        }
        say(host::close(id));
    }

    fn on_socket_closed(_id: u32) {}
}

export!(FiveM);
