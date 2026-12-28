//! « API map »: who calls what in the project, drawn from its code.

pub mod components;
pub mod layout;
pub mod rust;
pub mod scan;

use std::cell::RefCell;
use std::path::Path;

use absinthe_plugin_ui::{button, canvas, div, icon, rich, span, view, Event, Node, Style, Styled};

use layout::{method_color, Hit};
use scan::{Config, Map};

wit_bindgen::generate!({ world: "plugin-v2", path: "../../wit" });

use absinthe::plugin::host;

const ROOT: &str = "/project";

#[derive(Default)]
struct State {
    map: Map,
    focus: Option<String>,
    broken: bool,
    /// The description could not be read.
    error: Option<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

fn note(text: &str) -> Node {
    div().text_size(11.5).text_color("muted").child(rich([span(text)])).into()
}

/// One line of the list under the map.
fn line(id: String, badge: &str, color: &str, main: &str, aside: String) -> Node {
    div()
        .id(id)
        .h(26.)
        .flex_row()
        .flex_none()
        .items_center()
        .gap(10.)
        .px(12.)
        .rounded(6.)
        .cursor_pointer()
        .hover(|s| s.bg("hover"))
        .on_click()
        .child(div().w(52.).flex_none().text_size(10.5).font_semibold().text_color(color).child(rich([span(badge)])))
        .child(div().flex_1().min_w(0.).truncate().font_mono().text_size(12.).child(rich([span(main).mono()])))
        .child(div().flex_none().text_size(11.5).text_color("muted").child(rich([span(aside)])))
        .into()
}

/// What the list under the map shows: each row and where it leads.
fn rows(state: &State, french: bool) -> Vec<(Node, String, u32)> {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    let mut out = Vec::new();
    let mut add = |badge: &str, color: &str, main: &str, aside: String, file: &str, at: u32| {
        out.push((line(format!("row:{}", out.len()), badge, color, main, aside), file.to_string(), at));
    };
    if state.broken {
        for b in &state.map.broken {
            add("404", "danger", &b.path, format!("{} · {}:{}", b.app, b.file, b.line + 1), &b.file, b.line);
        }
        return out;
    }
    let Some(focus) = &state.focus else { return out };
    if let Some(app) = state.map.apps.iter().find(|a| &a.name == focus) {
        for r in &app.routes {
            let mut callers: Vec<&str> = state.map.links.iter().filter(|l| l.to == app.name && l.path == r.path && l.from != app.name).map(|l| l.from.as_str()).collect();
            callers.dedup();
            let who = if callers.is_empty() { t("no caller found", "aucun appelant trouvé").to_string() } else { callers.join(", ") };
            let guards = if r.guards.is_empty() { String::new() } else { format!("{} · ", r.guards.join(" ")) };
            add(&r.method, method_color(&r.method), &r.path, format!("{guards}{who}"), &r.file, r.line);
        }
    }
    for l in state.map.links.iter().filter(|l| &l.from == focus && &l.to != focus) {
        let (file, at) = l.evidence.first().cloned().unwrap_or_default();
        add("→", "accent", &l.path, format!("{} · {} {}", l.to, l.evidence.len(), t("places", "endroits")), &file, at);
    }
    out
}

fn render(state: &State, french: bool) -> String {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    let map = &state.map;
    let mut header = Vec::new();
    if state.focus.is_some() || state.broken {
        header.push(button("back", t("Whole map", "Toute la carte")).icon("arrow-left").ghost());
    }
    if !map.broken.is_empty() {
        header.push(button("broken", format!("{} {}", map.broken.len(), t("broken calls", "appels cassés"))).icon("alert-triangle").ghost());
    }
    header.push(button("refresh", "").icon("refresh").ghost().tooltip(t("Read the code again", "Relire le code")));

    let mut items: Vec<Node> = Vec::new();
    if let Some(e) = &state.error {
        items.push(div().px(16.).py(8.).text_size(12.).text_color("danger").child(rich([span(e.clone())])).into());
    }
    let internal = map.apps.iter().filter(|a| !a.external && a.host.is_none());
    let routes: usize = internal.clone().map(|a| a.routes.len()).sum();
    if internal.count() == 0 {
        let why = t("No app found: open a folder with a package.json or a Cargo.toml, or describe them in apicity.yml.", "Aucune application trouvée : ouvrez un dossier avec un package.json ou un Cargo.toml, ou décrivez-les dans apicity.yml.");
        items.push(div().flex_col().flex_1().items_center().justify_center().gap(10.).child(icon("route").color("muted")).child(note(why)).into());
    } else {
        let apps = map.apps.iter().filter(|a| !a.external && a.host.is_none()).count();
        let components = map.apps.iter().filter(|a| a.host.is_some()).count();
        let services = map.apps.iter().filter(|a| a.external).count();
        let summary = format!("{apps} {} · {routes} routes · {components} {} · {services} services · {} {}", t("apps", "applications"), t("components", "composants"), map.links.len(), t("links", "liens"));
        let title = state.focus.clone().unwrap_or_else(|| t("Whole map", "Vue d’ensemble").to_string());
        items.push(
            div()
                .flex_row()
                .flex_none()
                .items_center()
                .gap(12.)
                .px(16.)
                .py(10.)
                .child(div().text_size(15.).font_semibold().child(rich([span(title)])))
                .child(note(&summary))
                .child(div().flex_1())
                .child(note(t("Wheel: zoom · drag: move · click: isolate an app, open a route", "Molette : zoom · glisser : déplacer · clic : isoler une application, ouvrir une route")))
                .into(),
        );
        let drawing = layout::draw(map, state.focus.as_deref(), french);
        items.push(canvas("map", drawing.width, drawing.height, drawing.shapes).pointer().zoomable());
        let list: Vec<Node> = rows(state, french).into_iter().map(|r| r.0).collect();
        if !list.is_empty() {
            // A framed panel of its own: its title and columns stay, only the rows scroll.
            let (title, last) = if state.broken {
                (t("Broken calls", "Appels cassés"), t("Where", "Où"))
            } else {
                (t("Routes and calls", "Routes et appels"), t("Guards · callers", "Protections · appelants"))
            };
            let column = |text: &str| div().text_size(11.).font_semibold().text_color("muted").child(rich([span(text)]));
            let head = div().flex_row().flex_none().items_center().gap(10.).px(18.).py(6.).bg("hover")
                .child(column(t("Method", "Méthode")).w(52.).flex_none())
                .child(column(t("Path", "Chemin")).flex_1())
                .child(column(last).flex_none());
            let panel = div().flex_col().flex_none().mx(10.).my(10.).border_1().border_color("border").rounded(8.).bg("surface").overflow_hidden()
                .child(div().flex_none().px(12.).py(8.).text_size(12.5).font_semibold().child(rich([span(format!("{title} · {}", list.len()))])))
                .child(head)
                .child(div().id("details").flex_col().flex_none().max_h(220.).overflow_scroll().p(6.).children(list));
            items.push(panel.into());
        }
    }
    let mut view = view(items).header(header);
    view.style = Some(Style::default().p(0.).gap(0.).overflow_hidden());
    view.to_json()
}

/// The description named by the setting, else what the folders say.
fn config(project: &str) -> (Config, Option<String>) {
    let named = host::setting_get("config").filter(|s| !s.is_empty()).unwrap_or_else(|| "apicity.yml".into());
    let guessed = || scan::guess(Path::new(ROOT), project);
    match std::fs::read_to_string(Path::new(ROOT).join(&named)) {
        Ok(text) => match serde_yaml::from_str(&text) {
            Ok(config) => (config, None),
            Err(e) => (guessed(), Some(format!("{named}: {e}"))),
        },
        Err(_) => (guessed(), None),
    }
}

/// shortcut: the whole project is read in one call, which the IDE stops after a few seconds; a huge one needs the
/// reading spread over several calls.
fn read(project: &str) {
    let (config, error) = config(project);
    let map = scan::scan(&config, Path::new(ROOT));
    STATE.with_borrow_mut(|s| (s.map, s.error) = (map, error));
}

fn open(file: &str, at: u32) {
    if let Err(e) = host::open_file(file, at, 0) {
        host::notify(&format!("RouteMap: {e:?}"));
    }
}

/// `true`: the panel changed.
fn act(event: &Event, french: bool) -> bool {
    if event.event == "pointer" {
        let hit = STATE.with_borrow(|s| layout::draw(&s.map, s.focus.as_deref(), french).hit(event.x, event.y).cloned());
        return match hit {
            Some(Hit::Route(file, at)) => {
                open(&file, at);
                false
            }
            Some(Hit::App(name)) => {
                STATE.with_borrow_mut(|s| (s.focus, s.broken) = (Some(name), false));
                true
            }
            None => STATE.with_borrow_mut(|s| s.focus.take().is_some()),
        };
    }
    match event.id.as_str() {
        "refresh" => read(&event.context.project),
        "back" => STATE.with_borrow_mut(|s| (s.focus, s.broken) = (None, false)),
        "broken" => STATE.with_borrow_mut(|s| (s.focus, s.broken) = (None, true)),
        id => {
            let Some(i) = id.strip_prefix("row:").and_then(|i| i.parse::<usize>().ok()) else { return false };
            if let Some((_, file, at)) = STATE.with_borrow(|s| rows(s, french).into_iter().nth(i)) {
                open(&file, at);
            }
            return false;
        }
    }
    true
}

struct RouteMap;

impl Guest for RouteMap {
    fn activate() -> Result<(), String> {
        Ok(())
    }

    fn run_command(id: String, _args: String) -> Result<String, String> {
        Err(format!("unknown command {id}"))
    }

    fn on_event(_kind: String, _path: String) {}

    fn on_panel_message(_panel: String, message: String) -> Option<String> {
        let event = Event::parse(&message)?;
        let french = event.context.locale == "fr";
        let changed = match event.event.as_str() {
            "open" => {
                read(&event.context.project);
                true
            }
            "click" | "pointer" => act(&event, french),
            _ => false,
        };
        changed.then(|| STATE.with_borrow(|s| render(s, french)))
    }

    fn on_timer(_id: u32) {}
    fn on_process_output(_id: u32, _stderr: bool, _data: Vec<u8>) {}
    fn on_process_exit(_id: u32, _code: Option<i32>) {}
    fn on_socket_data(_id: u32, _data: Vec<u8>) {}
    fn on_socket_closed(_id: u32) {}
}

export!(RouteMap);

#[cfg(test)]
mod tests {
    use super::*;
    use absinthe_plugin_ui::Shape;
    use scan::{App, Link, Route};

    #[test]
    fn components_of_an_app_without_routes_of_its_own_never_cover_it() {
        let app = |name: &str, host: Option<&str>, external: bool| {
            let routes = host.map(|_| Route { method: "GET".into(), path: format!("/{name}"), file: "a.ts".into(), line: 0, guards: vec![] });
            App { name: name.into(), external, routes: routes.into_iter().collect(), host: host.map(Into::into) }
        };
        let link = |from: &str, to: &str| Link { from: from.into(), to: to.into(), path: "/".into(), declared: false, evidence: vec![] };
        let host = "gateway.example-domain.com";
        let map = Map {
            apps: vec![app(host, None, false), app("Better Auth", Some(host), false), app("Health", Some(host), false), app("PostgreSQL", None, true)],
            links: vec![link(host, "PostgreSQL")],
            broken: vec![],
        };
        let drawing = layout::draw(&map, None, true);
        // Each card is first drawn as its border.
        let cards: Vec<_> = drawing.shapes.iter().filter_map(|s| match s {
            Shape::Rect { x, y, w, h, color, .. } if color == "border" => Some((*x, *y, *w, *h)),
            _ => None,
        }).collect();
        assert_eq!(cards.len(), 4);
        for (i, a) in cards.iter().enumerate() {
            for b in &cards[i + 1..] {
                assert!(a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1, "{a:?} covers {b:?}");
            }
        }
    }

    #[test]
    fn a_click_isolates_an_app_and_its_routes_lead_to_the_code() {
        let route = Route { method: "GET".into(), path: "/api/x".into(), file: "api/a.ts".into(), line: 3, guards: vec!["member".into()] };
        let map = Map {
            apps: vec![App { name: "web".into(), external: false, routes: vec![], host: None }, App { name: "api".into(), external: false, routes: vec![route], host: None }],
            links: vec![Link { from: "web".into(), to: "api".into(), path: "/api/x".into(), declared: false, evidence: vec![] }],
            broken: vec![],
        };
        let found = |d: &layout::Drawing, wanted: Hit| {
            (0..d.width as u32).step_by(8).any(|x| (0..d.height as u32).step_by(6).any(|y| d.hit(x as f32, y as f32) == Some(&wanted)))
        };
        let whole = layout::draw(&map, None, true);
        assert!(found(&whole, Hit::App("api".into())) && !found(&whole, Hit::Route("api/a.ts".into(), 3)));
        assert!(found(&layout::draw(&map, Some("api"), true), Hit::Route("api/a.ts".into(), 3)));
        assert!(whole.shapes.iter().any(|s| matches!(s, Shape::Path { .. })));
        let state = State { map, focus: Some("api".into()), ..State::default() };
        let shown = render(&state, true);
        for wanted in ["member · web", "\"zoom\":true", "Toute la carte"] {
            assert!(shown.contains(wanted), "{wanted}: {shown}");
        }
        serde_json::from_str::<absinthe_plugin_ui::View>(&shown).unwrap();
    }
}
