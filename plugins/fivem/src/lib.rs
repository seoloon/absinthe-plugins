//! FiveM in the left column: the project's resources, checked as the files change, and the server.

wit_bindgen::generate!({ world: "plugin-v2", path: "../../wit" });

mod live;
mod natives;
mod resources;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use absinthe::plugin::host;
use absinthe_plugin_ui::{alert, button, card, div, entry, icon, input, log, menu, rich, span, switch, table, view, Div, Event, Node, Style, Styled, TableRow, Tone};
use live::{Player, ScriptError, Stamp};
use resources::Resource;
use serde_json::Value;

const ROOT: &str = "/project";
const PANEL: &str = "resources";
const CONSOLE: usize = 500;
/// Timers: read the resources again, show the console's new lines.
const SCAN: u32 = 1;
const FLUSH: u32 = 2;
/// Asks the running server who is there.
const POLL: u32 = 3;
const POLL_MS: u32 = 4000;
/// Generated, never committed: its `.gitignore` leaves everything out.
const NATIVES: &str = ".fivem/natives";
const ERRORS: usize = 30;
const HISTORY: usize = 10;

#[derive(Default)]
struct State {
    server: Option<u32>,
    console: Vec<String>,
    /// A line still being written by the server.
    partial: String,
    flushing: bool,
    /// The resource whose problems are unfolded.
    unfolded: Option<String>,
    /// The code of each resource as last seen (name → stamp); empty before the first look.
    stamps: BTreeMap<String, Stamp>,
    errors: Vec<ScriptError>,
    /// Commands typed, the last first.
    history: Vec<String>,
    players: Vec<Player>,
    /// Resources the server says it runs, and its places.
    running: Option<Vec<String>>,
    places: Option<u32>,
    socket: Option<u32>,
    /// Errors not yet in « Problèmes ».
    new_errors: bool,
    /// The next view empties the command field.
    empty_field: bool,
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

/// What the panel shows besides the resources, read from the project and the storage.
#[derive(Default)]
struct Shown {
    natives: bool,
    auto: bool,
    /// The server's console can be written to: started here, or a password is known.
    command: bool,
    /// The `server.cfg` found in the project.
    cfg: Option<String>,
}

fn section(title: String) -> Node {
    div().h(24.).flex_row().flex_none().items_center().px(8.).text_size(11.).font_semibold().text_color("muted").child(rich([span(title)])).into()
}

fn render(found: &[Resource], state: &State, shown: &Shown, fr: bool, project: &str) -> String {
    let t = |en: &'static str, french: &'static str| if fr { french } else { en };
    let running = state.server.is_some();
    // Answering, whoever started it.
    let up = running || state.running.is_some();
    let status: Node = div()
        .flex_row()
        .flex_none()
        .items_center()
        .gap(10.)
        .child(icon("server").color(if up { "success" } else { "muted" }))
        .child(
            div()
                .flex_col()
                .flex_1()
                .min_w(0.)
                .child(div().truncate().text_size(13.).font_semibold().child(rich([span(if up { t("Server running", "Serveur lancé") } else { t("Server stopped", "Serveur arrêté") })])))
                .child(div().truncate().text_size(11.5).text_color("muted").child(rich([span(shown.cfg.as_deref().unwrap_or(if up { t("Started outside the IDE", "Lancé hors de l’IDE") } else { t("Outside the project: start it yourself", "Hors du projet : lancez-le vous-même") }))]))),
        )
        .children(if running {
            Some(button("stop", t("Stop", "Arrêter")).icon("player-pause").danger())
        } else {
            // Only a server of the project can be started from here.
            (shown.cfg.is_some() && !up).then(|| button("start", t("Start", "Démarrer")).icon("player-play").primary())
        })
        .into();
    let auto: Node = div().flex_row().flex_none().items_center().child(switch("auto", t("Auto restart on save", "Redémarrage auto à l’enregistrement")).checked(shown.auto)).into();
    let mut top: Vec<Node> = vec![card("", [status, auto], [])];
    if shown.cfg.is_none() && !running && !shown.command {
        top.push(alert(Tone::Info, t(
            "Start your server as usual, then give its RCON password (rcon_password in its server.cfg): saving a resource restarts it.",
            "Lancez votre serveur comme d’habitude, puis donnez son mot de passe RCON (rcon_password dans son server.cfg) : enregistrer une ressource la redémarre.",
        )));
        top.push(button("password", t("Set the RCON password…", "Définir le mot de passe RCON…")).icon("key").into());
    }
    let server: Node = div().flex_col().flex_none().gap(8.).p(8.).children(top).into();
    let mut rows: Vec<Node> = Vec::new();
    if !shown.natives && !found.is_empty() {
        rows.push(div().flex_row().flex_none().px(8.).child(button("natives", t("Native completion", "Activer les natives")).icon("sparkles")).into());
    }
    if !found.is_empty() {
        rows.insert(0, section(format!("{} ({})", t("RESOURCES", "RESSOURCES"), found.len())));
    }
    for r in found {
        let name = resources::name(r, project);
        let up = state.running.as_ref().is_some_and(|all| all.iter().any(|n| n == name));
        let (mark, color) = match (r.issues.is_empty(), up) {
            (false, _) => ("alert-triangle", "warning"),
            (true, true) => ("player-play", "success"),
            (true, false) => ("package", "muted"),
        };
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
        let none = div().text_size(12.5).text_color("muted").child(rich([span(t("No resource (fxmanifest.lua) in this project.", "Aucune ressource (fxmanifest.lua) dans ce projet."))]));
        rows.push(div().flex_col().flex_none().items_center().gap(8.).py(24.).px(8.).child(icon("package").color("muted")).child(none).child(button("create", t("New resource", "Nouvelle ressource")).icon("plus")).into());
    }
    if !state.errors.is_empty() {
        rows.push(section(format!("{} ({})", t("SCRIPT ERRORS", "ERREURS DE SCRIPT"), state.errors.len())));
        for (i, e) in state.errors.iter().enumerate().rev() {
            let at = format!("{}/{}:{}", e.resource, e.file, e.line + 1);
            rows.push(row(format!("error:{i}")).tooltip(format!("{at} — {}", e.message)).child(icon("alert-circle").color("danger")).child(label(&format!("{at} {}", e.message))).into());
        }
    }
    let console = !state.console.is_empty();
    let mut list = div().id("list").flex_col().px(8.).children(rows);
    list = if console { list.max_h(260.).overflow_scroll().flex_none() } else { list.flex_1() };
    let mut items = vec![server, list.into()];
    if state.running.is_some() {
        let places = state.places.map_or_else(String::new, |p| format!("/{p}"));
        items.push(section(format!("{} ({}{places})", t("PLAYERS", "JOUEURS"), state.players.len())));
        if !state.players.is_empty() {
            let rows = state.players.iter().map(|p| TableRow { id: p.id.to_string(), cells: vec![p.id.to_string(), p.name.clone(), format!("{} ms", p.ping)] });
            items.push(table("players", ["ID", t("Name", "Nom"), "Ping"], rows));
        }
    }
    if !state.console.is_empty() {
        items.push(log("console", state.console.iter().map(String::as_str)).fill());
    }
    if shown.command {
        let field = input("command").placeholder(t("Server command… (Enter)", "Commande du serveur… (Entrée)"));
        items.push(if state.empty_field { field.value("") } else { field });
    }
    let mut view = view(items).header([
        button("create", "").icon("plus").ghost().tooltip(t("New resource", "Nouvelle ressource")),
        button("refresh", "").icon("refresh").ghost().tooltip(t("Check again", "Vérifier à nouveau")),
        menu("options", button("options-button", "").icon("dots").ghost().tooltip(t("Server options", "Options du serveur")), options(state, fr)),
    ]);
    view.style = Some(Style::default().p(0.).gap(6.));
    view.to_json()
}

fn options(state: &State, fr: bool) -> Vec<absinthe_plugin_ui::MenuEntry> {
    let t = |en: &'static str, french: &'static str| if fr { french } else { en };
    let mut entries = vec![
        entry("fxserver", t("Choose FXServer…", "Choisir FXServer…")).icon("server"),
        entry("password", t("Set the RCON password…", "Définir le mot de passe RCON…")).icon("key"),
        entry("natives", t("Install or update native completion", "Installer ou mettre à jour les natives")).icon("sparkles"),
        entry("clear", t("Clear the console and errors", "Vider la console et les erreurs")).icon("trash"),
    ];
    if !state.history.is_empty() {
        entries.push(absinthe_plugin_ui::separator_entry());
        entries.extend(state.history.iter().enumerate().map(|(i, c)| entry(format!("again:{i}"), c.clone()).icon("refresh")));
    }
    entries
}

fn found() -> Vec<Resource> {
    resources::scan(Path::new(ROOT))
}

fn auto_restart() -> bool {
    host::storage_get("auto-restart").as_deref() != Some("off")
}

/// The project's `server.cfg`, when there is one.
fn server_cfg() -> String {
    config().and_then(|c| std::fs::read_to_string(Path::new(ROOT).join(c)).ok()).unwrap_or_default()
}

/// The setting's port, else `server.cfg`'s, else FiveM's.
fn port() -> u16 {
    let set = host::setting_get("rcon-port").and_then(|p| p.trim().parse().ok()).filter(|p| *p != 0);
    set.or_else(|| live::cfg_value(&server_cfg(), "endpoint_add_tcp")?.rsplit(':').next()?.parse().ok()).unwrap_or(30120)
}

/// The remote console's password: the one typed here, else `server.cfg`'s.
fn known_password() -> Option<String> {
    host::secret_get("rcon").ok().flatten().filter(|p| !p.is_empty()).or_else(|| live::cfg_value(&server_cfg(), "rcon_password"))
}

fn drawn(found: &[Resource]) -> String {
    let (fr, project) = context();
    let shown = Shown {
        natives: Path::new(ROOT).join(NATIVES).join("runtime.lua").is_file(),
        auto: auto_restart(),
        cfg: config(),
        command: STATE.with_borrow(|s| s.server.is_some()) || (!found.is_empty() && known_password().is_some()),
    };
    let view = STATE.with_borrow(|s| render(found, s, &shown, fr, &project));
    STATE.with_borrow_mut(|s| s.empty_field = false);
    view
}

fn post() {
    host::post_to_panel(PANEL, &drawn(&found()));
}

/// The resources read again: their problems to « Problèmes », their number to the icon.
fn check() -> Vec<Resource> {
    let found = found();
    // First: a restarted resource's errors leave « Problèmes » with it.
    restart_changed(&found);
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
    publish_errors(&found);
    host::set_badge(PANEL, found.iter().map(|r| r.issues.len() as u32).sum());
    found
}

/// Where a script error is, from the project.
fn error_file(found: &[Resource], e: &ScriptError, project: &str) -> Option<String> {
    let r = found.iter().find(|r| resources::name(r, project) == e.resource)?;
    let file = if r.path.is_empty() { e.file.clone() } else { format!("{}/{}", r.path, e.file) };
    Path::new(ROOT).join(&file).is_file().then_some(file)
}

fn diagnostic(line: u32, severity: host::Severity, message: String) -> host::Diagnostic {
    host::Diagnostic { start_line: line, start_character: 0, end_line: line, end_character: 200, severity, message, code: None }
}

/// The console's errors to « Problèmes », one list a file.
fn publish_errors(found: &[Resource]) {
    let project = context().1;
    let mut files: BTreeMap<String, Vec<host::Diagnostic>> = BTreeMap::new();
    for e in STATE.with_borrow(|s| s.errors.clone()) {
        if let Some(file) = error_file(found, &e, &project) {
            files.entry(file).or_default().push(diagnostic(e.line, host::Severity::Error, e.message));
        }
    }
    for (file, list) in files {
        say(host::publish_diagnostics(&file, &list));
    }
}

/// The resources saved since the last look are restarted on the server.
fn restart_changed(found: &[Resource]) {
    let project = context().1;
    let now: BTreeMap<String, Stamp> = found.iter().map(|r| (resources::name(r, &project).to_string(), live::stamp(&Path::new(ROOT).join(&r.path)))).collect();
    let (before, running, own) = STATE.with_borrow_mut(|s| (std::mem::replace(&mut s.stamps, now.clone()), s.running.clone(), s.server.is_some()));
    if before.is_empty() || !auto_restart() || !(own || known_password().is_some()) {
        return;
    }
    let commands = live::restarts(&before, &now, running.as_deref());
    STATE.with_borrow_mut(|s| s.errors.retain(|e| !commands.iter().any(|c| c.ends_with(&format!(" {}", e.resource)))));
    for command in commands {
        send(&command);
    }
}

fn get(path: &str) -> Option<Vec<u8>> {
    let request = host::Request { method: "GET".into(), url: format!("http://127.0.0.1:{}/{path}", port()), headers: vec![], body: None };
    host::fetch(&request).ok().filter(|r| r.status == 200).map(|r| r.body)
}

/// Asks who is there, then again while a server answers.
fn watch() {
    poll();
    if STATE.with_borrow(|s| s.server.is_some() || s.running.is_some()) {
        host::set_timer(POLL, POLL_MS, false);
    }
}

fn poll() {
    let info = get("info.json").and_then(|b| live::info(&b));
    let players = info.as_ref().and_then(|_| get("players.json")).and_then(|b| live::players(&b));
    STATE.with_borrow_mut(|s| {
        (s.running, s.places) = info.map_or((None, None), |(r, p)| (Some(r), p));
        s.players = players.unwrap_or_default();
    });
}

/// The natives from FiveM's own files, and `.luarc.json` so that the language server reads them.
fn install_natives() {
    let download = |url: &str| -> Result<Vec<u8>, String> {
        let request = host::Request { method: "GET".into(), url: url.into(), headers: vec![], body: None };
        match host::fetch(&request) {
            Ok(r) if r.status == 200 => Ok(r.body),
            Ok(r) => Err(format!("HTTP {}", r.status)),
            Err(e) => Err(format!("{e:?}")),
        }
    };
    let written = (|| -> Result<usize, String> {
        let sources = [download(natives::SOURCES[0])?, download(natives::SOURCES[1])?];
        let (files, count) = natives::generate(&[&sources[0], &sources[1]])?;
        // What a former version wrote under other names would be read too.
        if let Ok(old) = std::fs::read_dir(Path::new(ROOT).join(NATIVES)) {
            for stale in old.flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| !files.iter().any(|f| f.0 == *n)) {
                host::write_file(&format!("{NATIVES}/{stale}"), b"---@meta\n").map_err(|e| format!("{e:?}"))?;
            }
        }
        let put = |path: String, text: &str| host::write_file(&path, text.as_bytes()).map_err(|e| format!("{e:?}"));
        put(".fivem/.gitignore".into(), "*\n")?;
        for (name, body) in &files {
            put(format!("{NATIVES}/{name}"), body)?;
        }
        let existing = std::fs::read_to_string(Path::new(ROOT).join(".luarc.json")).ok();
        let config = natives::luarc(existing.as_deref(), NATIVES).map_err(|e| format!(".luarc.json: {e}"))?;
        put(".luarc.json".into(), &config)?;
        Ok(count)
    })();
    match written {
        Ok(count) => host::notify(&format!("FiveM: {count} {}", word("natives ready. Restart the Lua server if completion does not follow.", "natives prêtes. Redémarrez le serveur Lua si la complétion ne suit pas."))),
        Err(e) => host::notify(&format!("FiveM: {}: {e}", word("natives not installed", "natives non installées"))),
    }
}

fn password(ask: bool) -> Option<String> {
    let kept = known_password();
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
    // One socket at a time, left open: the answer may come in several pieces.
    if let Some(old) = STATE.with_borrow_mut(|s| s.socket.take()) {
        let _ = host::close(old);
    }
    match host::connect(host::Protocol::Udp, "127.0.0.1", port()) {
        Ok(socket) => {
            STATE.with_borrow_mut(|s| s.socket = Some(socket));
            say(host::send(socket, &resources::rcon(&password, command)));
        }
        Err(e) => say(Err(e)),
    }
}

/// A line typed in the panel.
fn typed(command: &str) {
    let command = command.trim();
    if command.is_empty() {
        return;
    }
    STATE.with_borrow_mut(|s| {
        s.history.retain(|c| c != command);
        s.history.insert(0, command.to_string());
        s.history.truncate(HISTORY);
        push(s, format!("> {command}"));
        s.empty_field = true;
    });
    send(command);
}

fn push(s: &mut State, line: String) {
    s.console.push(line);
    let extra = s.console.len().saturating_sub(CONSOLE);
    s.console.drain(..extra);
}

fn choose_server() -> Option<String> {
    let path = host::pick_program(word("Choose FXServer", "Choisir FXServer"))?;
    say(host::storage_set("fxserver", Some(&path)));
    Some(path)
}

/// `server.cfg`: the setting's, else the first at most two folders down.
fn config() -> Option<String> {
    if let Some(set) = host::setting_get("server-cfg").filter(|s| !s.is_empty()) {
        return Some(set.replace('\\', "/")).filter(|p| Path::new(ROOT).join(p).is_file());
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
                s.errors.clear();
                s.running = None;
            });
            host::set_timer(POLL, POLL_MS, false);
            say(host::set_status("server", word("FiveM: running", "FiveM : lancé"), None, Some("seoloon.fivem.open")));
        }
        Err(e) => host::notify(&format!(
            "FiveM: {} ({e:?})",
            word("FXServer did not start. The program must be outside the project, and the project trusted. Choose it again from the panel's menu.", "FXServer n’a pas démarré. Le programme doit être hors du projet, et le projet approuvé. Rechoisissez-le depuis le menu du panneau.")
        )),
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
                STATE.with_borrow_mut(|s| {
                    s.console.clear();
                    s.errors.clear();
                });
                return true;
            }
            "natives" => {
                install_natives();
                return true;
            }
            other => {
                let again = other.strip_prefix("again:").and_then(|i| i.parse::<usize>().ok());
                if let Some(command) = again.and_then(|i| STATE.with_borrow(|s| s.history.get(i).cloned())) {
                    typed(&command);
                    return true;
                }
            }
        }
        return false;
    }
    match event.id.as_str() {
        "refresh" => {
            watch();
            return true;
        }
        "natives" => {
            install_natives();
            return true;
        }
        "auto" => {
            let on = !auto_restart();
            say(host::storage_set("auto-restart", Some(if on { "on" } else { "off" })));
            return true;
        }
        "password" => {
            password(true);
            return true;
        }
        "create" => create(),
        "start" => start(),
        "stop" => {
            if let Some(id) = STATE.with_borrow(|s| s.server) {
                say(host::kill(id));
            }
        }
        id => {
            if let Some(i) = id.strip_prefix("error:").and_then(|i| i.parse::<usize>().ok()) {
                if let Some(e) = STATE.with_borrow(|s| s.errors.get(i).cloned()) {
                    match error_file(found, &e, project) {
                        Some(file) => say(host::open_file(&file, e.line, 0)),
                        None => host::notify(word("FiveM: this file is not in the project.", "FiveM : ce fichier n’est pas dans le projet.")),
                    }
                }
                return false;
            }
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
                    STATE.with_borrow_mut(|s| s.errors.retain(|e| e.resource != name));
                    send("refresh");
                    send(&format!("ensure {name}"));
                }
                "halt" => send(&format!("stop {name}")),
                _ => {}
            }
        }
    }
    event.id == "start"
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
            "natives" => {
                install_natives();
                Ok(String::new())
            }
            other => Err(format!("unknown command {other}")),
        }
    }

    fn on_event(kind: String, _path: String) {
        if kind == "files-changed" || kind == "project-opened" {
            // One timer: a burst of saves is one look.
            host::set_timer(SCAN, 500, false);
        }
    }

    fn on_panel_message(_panel: String, message: String) -> Option<String> {
        let event = Event::parse(&message)?;
        let _ = host::storage_set("context", Some(&format!("{}\n{}", event.context.locale, event.context.project)));
        match event.event.as_str() {
            "open" => {
                watch();
                Some(drawn(&check()))
            }
            "submit" if event.id == "command" => {
                typed(event.value("command"));
                Some(drawn(&found()))
            }
            "change" if event.id == "auto" => {
                act(&event, &[], &event.context.project);
                Some(drawn(&found()))
            }
            "click" | "menu" => {
                let found = found();
                act(&event, &found, &event.context.project).then(|| drawn(&check()))
            }
            _ => None,
        }
    }

    fn on_timer(id: u32) {
        if id == FLUSH {
            let new = STATE.with_borrow_mut(|s| {
                s.flushing = false;
                std::mem::take(&mut s.new_errors)
            });
            let found = found();
            if new {
                publish_errors(&found);
            }
            return host::post_to_panel(PANEL, &drawn(&found));
        }
        if id == POLL {
            if STATE.with_borrow(|s| s.server.is_some() || s.running.is_some()) {
                watch();
                post();
            }
            return;
        }
        let found = check();
        host::post_to_panel(PANEL, &drawn(&found));
    }

    fn on_process_output(_id: u32, _stderr: bool, data: Vec<u8>) {
        STATE.with_borrow_mut(|s| {
            s.partial.push_str(&String::from_utf8_lossy(&data));
            while let Some(end) = s.partial.find('\n') {
                let line: String = s.partial.drain(..=end).collect();
                let line = resources::plain(line.trim_end_matches('\n'));
                if let Some(error) = live::script_error(&line) {
                    if !s.errors.contains(&error) {
                        s.errors.push(error);
                        let extra = s.errors.len().saturating_sub(ERRORS);
                        s.errors.drain(..extra);
                        s.new_errors = true;
                    }
                }
                push(s, line);
            }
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
                (s.running, s.places) = (None, None);
                s.players.clear();
                s.console.push(format!("> {} ({})", word("Server stopped", "Serveur arrêté"), code.map_or_else(|| "-".into(), |c| c.to_string())));
            }
        });
        say(host::clear_status("server"));
        post();
    }

    fn on_socket_data(_id: u32, data: Vec<u8>) {
        // The remote console's answer: `\xff\xff\xff\xffprint …`.
        let text = String::from_utf8_lossy(data.get(4..).unwrap_or_default()).into_owned();
        let text = resources::plain(text.strip_prefix("print ").unwrap_or(&text));
        STATE.with_borrow_mut(|s| {
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                push(s, line.to_string());
            }
            flush_soon(s);
        });
    }

    fn on_socket_closed(_id: u32) {}
}

export!(FiveM);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_shows_what_the_server_says() {
        let resource = Resource { path: "resources/shop".into(), manifest: "resources/shop/fxmanifest.lua".into(), issues: vec![] };
        let state = State {
            server: Some(1),
            running: Some(vec!["shop".into()]),
            places: Some(48),
            players: vec![Player { id: 1, name: "Ana".into(), ping: 20 }],
            errors: vec![ScriptError { resource: "shop".into(), file: "a.lua".into(), line: 2, message: "boom".into() }],
            history: vec!["status".into()],
            empty_field: true,
            ..State::default()
        };
        let view = render(&[resource], &state, &Shown { natives: false, auto: true, command: true, cfg: Some("server.cfg".into()) }, true, "p");
        for wanted in ["JOUEURS (1/48)", "Ana", "shop/a.lua:3 boom", "\"command\"", "again:0", "natives", "player-play"] {
            assert!(view.contains(wanted), "{wanted}: {view}");
        }
        serde_json::from_str::<absinthe_plugin_ui::View>(&view).unwrap();
    }

    #[test]
    fn a_server_outside_the_project_is_reached_not_started() {
        let alone = render(&[], &State::default(), &Shown::default(), true, "p");
        for wanted in ["Hors du projet", "RCON", "\"password\"", "Nouvelle ressource"] {
            assert!(alone.contains(wanted), "{wanted}: {alone}");
        }
        assert!(!alone.contains("\"start\""), "{alone}");
        let state = State { running: Some(vec![]), ..State::default() };
        let answering = render(&[], &state, &Shown { command: true, ..Shown::default() }, true, "p");
        for wanted in ["Serveur lancé", "JOUEURS (0)"] {
            assert!(answering.contains(wanted), "{wanted}: {answering}");
        }
        serde_json::from_str::<absinthe_plugin_ui::View>(&answering).unwrap();
    }
}
