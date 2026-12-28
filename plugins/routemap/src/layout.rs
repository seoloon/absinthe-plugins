//! The map drawn: callers on the left, APIs in the middle, external services on the right, one ribbon a link (APIcity's
//! « Circuit »). With a focus, that app in the middle with its routes, its callers left and what it calls right.

use std::collections::{BTreeMap, BTreeSet};

use absinthe_plugin_ui::Shape;

use crate::scan::{App, Map, Route};

const WIDTH: [f32; 3] = [220., 290., 200.];
const AISLE: f32 = 260.;
const GAP: f32 = 18.;
const HEAD: f32 = 56.;
const PIN: f32 = 26.;
const MARGIN: f32 = 40.;
const TITLES: f32 = 34.;
/// In the whole map, a component hangs under its app: this much closer, and indented.
const TUCK: f32 = 10.;
const INDENT: f32 = 26.;
/// shortcut: routes beyond this are counted, not drawn (the list under the map has them all).
const MOST_PINS: usize = 30;
const PALETTE: [&str; 8] = ["#a3e635", "#60a5fa", "#f472b6", "#fbbf24", "#34d399", "#a78bfa", "#fb923c", "#22d3ee"];

#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    App(String),
    Route(String, u32),
}

pub struct Drawing {
    pub width: f32,
    pub height: f32,
    pub shapes: Vec<Shape>,
    /// `(x, y, w, h)` and what a click there means; the last wins.
    hits: Vec<((f32, f32, f32, f32), Hit)>,
}

impl Drawing {
    pub fn hit(&self, x: f32, y: f32) -> Option<&Hit> {
        self.hits.iter().rev().find(|((hx, hy, w, h), _)| x >= *hx && x <= hx + w && y >= *hy && y <= hy + h).map(|h| &h.1)
    }
}

pub fn method_color(method: &str) -> &'static str {
    match method {
        "GET" => "#60a5fa",
        "POST" => "#4ade80",
        "PUT" => "#fbbf24",
        "PATCH" => "#c084fc",
        "DELETE" => "#f87171",
        _ => "#94a3b8",
    }
}

/// The column of the whole map. An app serving through its components only is an API too: they hang in its column.
fn kind(a: &App, map: &Map) -> usize {
    match () {
        _ if a.external => 2,
        _ if a.routes.is_empty() && a.host.is_none() && !map.apps.iter().any(|c| c.host.as_ref() == Some(&a.name)) => 0,
        _ => 1,
    }
}

fn cut(text: &str, most: usize) -> String {
    let n = text.chars().count();
    if n <= most { text.to_string() } else { format!("…{}", text.chars().skip(n + 1 - most).collect::<String>()) }
}

/// `1 route`, `2 routes`.
pub fn counted(n: usize, one: &str, stem: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {stem}s") }
}

struct Card<'a> {
    app: &'a App,
    color: &'static str,
    column: usize,
    pins: Vec<&'a Route>,
    more: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn rect(x: f32, y: f32, w: f32, h: f32, color: impl Into<String>, radius: f32) -> Shape {
    Shape::Rect { x, y, w, h, color: color.into(), radius }
}

fn text(x: f32, y: f32, text: impl Into<String>, color: &str, size: f32) -> Shape {
    Shape::Text { x, y, text: text.into(), color: color.into(), size: Some(size) }
}

/// A bezier from `a` to `b` as `n` segments, bent by `bend` at each end.
fn curve(a: (f32, f32), b: (f32, f32), bend: (f32, f32), n: usize) -> Vec<(f32, f32)> {
    (0..=n).map(|i| {
        let t = i as f32 / n as f32;
        let u = 1. - t;
        let weights = [u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t];
        let xs = [a.0, a.0 + bend.0, b.0 + bend.1, b.0];
        let ys = [a.1, a.1, b.1, b.1];
        (xs.iter().zip(weights).map(|(x, w)| x * w).sum(), ys.iter().zip(weights).map(|(y, w)| y * w).sum())
    }).collect()
}

pub fn draw(map: &Map, focus: Option<&str>, french: bool) -> Drawing {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    let focus = focus.filter(|f| map.apps.iter().any(|a| a.name == *f));
    // `(from, to, route aimed at)` → paths called, declared only.
    let mut wires: BTreeMap<(&str, &str, &str), (BTreeSet<&str>, bool)> = BTreeMap::new();
    // In the whole map that one is drawn as the tie between the two cards.
    let mounts = |from: &str, to: &str| focus.is_none() && map.apps.iter().any(|a| a.name == to && a.host.as_deref() == Some(from));
    for l in map.links.iter().filter(|l| l.from != l.to && !mounts(&l.from, &l.to)) {
        if focus.is_some_and(|f| l.from != f && l.to != f) {
            continue;
        }
        let pin = if focus == Some(l.to.as_str()) { l.path.as_str() } else { "" };
        let wire = wires.entry((&l.from, &l.to, pin)).or_insert((BTreeSet::new(), true));
        wire.0.insert(&l.path);
        wire.1 &= l.declared;
    }

    let shown = |a: &App| focus.is_none_or(|f| a.name == f || wires.keys().any(|w| w.0 == a.name || w.1 == a.name));
    let mut cards: Vec<Card> = map.apps.iter().enumerate().filter(|(_, a)| shown(a)).map(|(i, app)| {
        let column = match focus {
            Some(f) if app.name == f => 1,
            Some(_) if wires.keys().any(|w| w.0 == app.name) => 0,
            Some(_) => 2,
            None => kind(app, map),
        };
        let mut pins: Vec<&Route> = if focus == Some(app.name.as_str()) { app.routes.iter().collect() } else { Vec::new() };
        // Called routes first, then by address.
        pins.sort_by_key(|r| (!wires.keys().any(|w| w.1 == app.name && w.2 == r.path), r.path.clone(), r.method.clone()));
        let more = pins.len().saturating_sub(MOST_PINS);
        pins.truncate(MOST_PINS);
        let w = if focus == Some(app.name.as_str()) { 420. } else { WIDTH[kind(app, map)] };
        let h = if pins.is_empty() { if app.external { 40. } else { HEAD } } else { HEAD + (pins.len() as f32 + if more > 0 { 1. } else { 0. }) * PIN + 10. };
        let worn = app.host.as_ref().and_then(|h| map.apps.iter().position(|a| &a.name == h)).unwrap_or(i);
        Card { app, color: PALETTE[worn % PALETTE.len()], column, pins, more, x: 0., y: 0., w, h }
    }).collect();

    // Columns side by side, each centred; a card moves toward the middle of what it links to.
    let hung = |k: &Card| focus.is_none() && k.app.host.is_some();
    let tall = |cards: &[Card], c: usize| cards.iter().filter(|k| k.column == c).map(|k| k.h + if hung(k) { TUCK } else { GAP }).sum::<f32>() - GAP;
    let height = (0..3).map(|c| tall(&cards, c)).fold(HEAD, f32::max);
    let mut x = MARGIN;
    for c in 0..3 {
        let width = cards.iter().filter(|k| k.column == c).map(|k| k.w).fold(0., f32::max);
        if width == 0. {
            continue;
        }
        cards.iter_mut().filter(|k| k.column == c).for_each(|k| (k.x, k.w) = (x, width));
        x += width + AISLE;
    }
    let stack = |cards: &mut Vec<Card>, c: usize| {
        let n = cards.iter().filter(|k| k.column == c).count();
        let gap = GAP + if n > 1 { ((height - tall(cards, c)) / (n - 1) as f32).min(48.) } else { 0. };
        let space = |k: &Card| if hung(k) { TUCK } else { gap };
        let total: f32 = cards.iter().filter(|k| k.column == c).map(|k| k.h + space(k)).sum::<f32>() - gap;
        let mut y = MARGIN + TITLES + (height - total) / 2.;
        let mut first = true;
        for k in cards.iter_mut().filter(|k| k.column == c) {
            if !first {
                y += space(k);
            }
            first = false;
            k.y = y;
            y += k.h;
        }
    };
    (0..3).for_each(|c| stack(&mut cards, c));
    for c in [0, 2, 1, 0, 2] {
        let pull: BTreeMap<String, f32> = cards.iter().filter(|k| k.column == c).map(|k| {
            let linked: Vec<f32> = wires.keys().filter_map(|w| {
                let other = if w.0 == k.app.name { w.1 } else if w.1 == k.app.name { w.0 } else { return None };
                cards.iter().find(|o| o.app.name == other && o.column != c).map(|o| o.y + o.h / 2.)
            }).collect();
            (k.app.name.clone(), if linked.is_empty() { f32::MAX } else { linked.iter().sum::<f32>() / linked.len() as f32 })
        }).collect();
        cards.sort_by(|a, b| a.column.cmp(&b.column).then_with(|| if a.column == c { pull[&a.app.name].total_cmp(&pull[&b.app.name]) } else { std::cmp::Ordering::Equal }));
        stack(&mut cards, c);
    }
    if focus.is_none() {
        // Each component right under its app, indented.
        let (hanging, mut placed): (Vec<Card>, Vec<Card>) = cards.into_iter().partition(|k| k.app.host.is_some());
        for mut k in hanging {
            let host = k.app.host.clone().unwrap_or_default();
            let after = placed.iter().rposition(|p| p.app.name == host || p.app.host.as_ref() == Some(&host));
            if let Some(i) = after {
                (k.column, k.x, k.w) = (placed[i].column, placed.iter().find(|p| p.app.name == host).map_or(k.x, |p| p.x + INDENT), placed.iter().find(|p| p.app.name == host).map_or(k.w, |p| p.w - INDENT));
            }
            placed.insert(after.map_or(placed.len(), |i| i + 1), k);
        }
        cards = placed;
        stack(&mut cards, 1);
    }

    let mut shapes = Vec::new();
    let mut hits = Vec::new();
    for (c, title) in match focus {
        Some(_) => [t("CALLED BY", "APPELÉE PAR"), "", t("CALLS", "APPELLE")],
        None => [t("CALLERS", "APPELANTS"), t("APIS", "API"), "SERVICES"],
    }
    .into_iter().enumerate() {
        if let Some(k) = cards.iter().find(|k| k.column == c) {
            shapes.push(text(k.x + 2., MARGIN, title, "muted", 11.));
        }
    }

    // Each end has its own place along the card's edge.
    let find = |name: &str| cards.iter().find(|k| k.app.name == name);
    let mut ends: BTreeMap<(&str, bool), usize> = BTreeMap::new();
    let mut counts: BTreeMap<(&str, bool), usize> = BTreeMap::new();
    let sides: Vec<_> = wires.iter().filter_map(|(key, value)| {
        let (a, b) = (find(key.0)?, find(key.1)?);
        let right = b.x > a.x;
        *counts.entry((key.0, right)).or_default() += 1;
        if key.2.is_empty() {
            *counts.entry((key.1, !right)).or_default() += 1;
        }
        Some((*key, value, a, b, right))
    }).collect();
    let mut place = |k: &Card, name, right: bool| -> (f32, f32) {
        let i = ends.entry((name, right)).or_default();
        let n = counts[&(name, right)];
        let band = if k.pins.is_empty() { k.h } else { HEAD };
        let y = k.y + band * (*i as f32 + 1.) / (n as f32 + 1.);
        *i += 1;
        (if right { k.x + k.w } else { k.x }, y)
    };
    let segments = if sides.len() > 120 { 10 } else { 22 };
    let mut dots = Vec::new();
    for ((from, to, pin), (paths, declared), a, b, right) in sides {
        let start = place(a, from, right);
        let row = b.pins.iter().position(|r| r.path == pin);
        let end = match row {
            Some(i) if !pin.is_empty() => (if right { b.x } else { b.x + b.w }, b.y + HEAD + (i as f32 + 0.5) * PIN),
            _ if pin.is_empty() => place(b, to, !right),
            _ => (if right { b.x } else { b.x + b.w }, b.y + HEAD / 2.),
        };
        // Within a column: around by the left.
        let (start, end, bend) = if a.column == b.column {
            ((a.x, start.1), (b.x, end.1), (-70., -70.))
        } else {
            let half = (end.0 - start.0) / 2.;
            (start, end, (half, -half))
        };
        let width = (1. + (paths.len() as f32).sqrt()).min(9.);
        let points = curve(start, end, bend, segments);
        let color = format!("{}{}", a.color, if focus.is_some() { "b0" } else { "70" });
        if *declared {
            shapes.extend(points.chunks(2).filter(|p| p.len() == 2).map(|p| Shape::Path { points: p.to_vec(), color: color.clone(), width: Some(width), closed: false }));
        } else {
            shapes.push(Shape::Path { points, color, width: Some(width), closed: false });
        }
        dots.push(Shape::Circle { x: end.0, y: end.1, r: 3.5, color: a.color.into() });
    }

    for k in cards.iter().filter(|k| hung(k)) {
        if let Some(host) = cards.iter().find(|h| Some(&h.app.name) == k.app.host.as_ref()) {
            let (x, middle) = (host.x + INDENT / 2., k.y + k.h / 2.);
            shapes.push(Shape::Path { points: vec![(x, host.y + host.h), (x, middle), (k.x, middle)], color: host.color.into(), width: Some(1.5), closed: false });
        }
    }

    for k in &cards {
        let Card { app, color, x, y, w, h, .. } = *k;
        let chosen = focus == Some(app.name.as_str());
        let radius = if app.external { 20. } else { 12. };
        shapes.push(rect(x, y, w, h, if chosen { color } else { "border" }, radius));
        let inset = if chosen { 1.5 } else { 1. };
        shapes.push(rect(x + inset, y + inset, w - 2. * inset, h - 2. * inset, "surface", radius - inset));
        hits.push(((x, y, w, h), Hit::App(app.name.clone())));
        let name = cut(&app.name, ((w - 50.) / 8.) as usize);
        if app.external {
            shapes.push(Shape::Circle { x: x + 20., y: y + h / 2., r: 4., color: color.into() });
            shapes.push(text(x + 34., y + h / 2. - 9., name, "foreground", 13.));
            continue;
        }
        shapes.push(rect(x + 14., y + 14., 4., HEAD - 28., color, 2.));
        shapes.push(text(x + 28., y + 9., name, "foreground", 14.));
        let callers = map.links.iter().filter(|l| l.to == app.name && l.from != app.name).map(|l| &l.from).collect::<BTreeSet<_>>().len();
        let called = map.links.iter().filter(|l| l.from == app.name && l.to != app.name).map(|l| &l.to).collect::<BTreeSet<_>>().len();
        let under = if let Some(host) = &app.host {
            format!("{} {host} · {}", t("component of", "composant de"), counted(app.routes.len(), "route", "route"))
        } else if app.routes.is_empty() {
            format!("{} {called}", t("calls", "appelle"))
        } else {
            format!("{} · {}", counted(app.routes.len(), "route", "route"), counted(callers, t("caller", "appelant"), t("caller", "appelant")))
        };
        shapes.push(text(x + 28., y + 31., cut(&under, ((w - 36.) / 6.) as usize), "muted", 11.));
        for (i, r) in k.pins.iter().enumerate() {
            let top = y + HEAD + i as f32 * PIN;
            let tint = method_color(&r.method);
            shapes.push(rect(x + 8., top + 2., w - 16., PIN - 4., "hover", 6.));
            shapes.push(rect(x + 14., top + 5., 50., PIN - 10., format!("{tint}2e"), 4.));
            shapes.push(text(x + 18., top + 6., r.method.clone(), tint, 10.));
            let used = wires.keys().any(|w| w.1 == app.name && w.2 == r.path);
            shapes.push(text(x + 72., top + 5., cut(&r.path, ((w - 90.) / 6.8) as usize), if used { "foreground" } else { "muted" }, 12.));
            hits.push(((x + 8., top, w - 16., PIN), Hit::Route(r.file.clone(), r.line)));
        }
        if k.more > 0 {
            shapes.push(text(x + 18., y + HEAD + k.pins.len() as f32 * PIN + 5., format!("+ {}", counted(k.more, "route", "route")), "muted", 11.));
        }
    }
    shapes.extend(dots);
    let width = cards.iter().map(|k| k.x + k.w).fold(400., f32::max) + MARGIN;
    Drawing { width: width.min(8000.), height: (height + 2. * MARGIN + TITLES).min(8000.), shapes, hits }
}
