//! The panel: search, one tab a set, the grid, and what is chosen at the bottom.

use absinthe_plugin_ui::{button, choice, div, image, input, entry, rich, select, span, view, Node, Style, Styled};
use base64::Engine as _;

use crate::catalog::{Catalog, SETS};
use crate::code::{self, Format, FORMATS};

/// Icons a page of the grid holds.
const PAGE: usize = 180;

#[derive(Default, Clone)]
pub struct State {
    pub query: String,
    pub set: Option<usize>,
    /// `None`: what the open file calls for.
    pub format: Option<Format>,
    pub selected: Option<usize>,
    pub pages: usize,
}

fn picture(catalog: &Catalog, i: usize, color: &str, size: f32) -> Node {
    let svg = catalog.icons[i].svg(color, size as u16);
    let mut node = image(base64::engine::general_purpose::STANDARD.encode(svg), "svg");
    if let Node::Image { width, height, .. } = &mut node {
        (*width, *height) = (Some(size), Some(size));
    }
    node
}

fn cell(catalog: &Catalog, i: usize, color: &str, side: f32, size: f32, chosen: bool) -> Node {
    let icon = &catalog.icons[i];
    let mut cell = div()
        .id(format!("i:{i}"))
        .w(side)
        .h(side)
        .flex_none()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(8.)
        .cursor_pointer()
        .hover(|s| s.bg("hover"))
        .on_click()
        .context([entry("insert", "Insert"), entry("copy", "Copy code"), entry("svg", "Copy SVG"), entry("name", "Copy name")])
        .child(picture(catalog, i, color, size));
    cell.tooltip = Some(format!("{} · {}", icon.name, SETS[icon.set].label));
    if chosen {
        cell = cell.bg("surface");
    }
    cell.into()
}

fn muted(text: impl Into<String>) -> Node {
    div().text_size(11.5).text_color("muted").child(rich([span(text.into())])).into()
}

pub fn render(catalog: &Catalog, state: &State, french: bool, dark: bool) -> String {
    let t = |en: &'static str, fr: &'static str| if french { fr } else { en };
    let color = if dark { "#e4e4e7" } else { "#27272a" };
    let found = catalog.search(&state.query, state.set);
    let shown = found.len().min(PAGE * state.pages.max(1));

    // Our own tabs: they wrap in a narrow panel.
    let chips: Vec<Node> = std::iter::once((None, t("All", "Tout"))).chain(SETS.iter().enumerate().map(|(n, s)| (Some(n), s.label))).map(|(set, label)| {
        let chip = div().id(format!("set:{}", set.map_or("all", |n| SETS[n].id))).px(10.).py(3.).rounded(6.).text_size(12.).cursor_pointer().on_click().child(rich([span(label)]));
        if set == state.set { chip.bg("accent").text_color("background").font_semibold().into() } else { chip.text_color("muted").hover(|s| s.bg("hover")).into() }
    }).collect();
    let formats = std::iter::once(choice("auto", t("Automatic", "Automatique"))).chain(FORMATS.iter().map(|f| choice(f.1, f.2)));
    let top = div()
        .flex_col()
        .flex_none()
        .gap(8.)
        .p(10.)
        .child(input("search").placeholder(t("Search: heart, arrow left, settings…", "Chercher : cœur, flèche gauche, réglages…")).on_change())
        .child(div().flex_row().flex_wrap().gap(4.).children(chips))
        .child(
            div()
                .flex_row()
                .items_center()
                .gap(8.)
                .child(muted(format!("{} {}", found.len(), t("icons", "icônes"))))
                .child(div().flex_1())
                .child(select("format", formats).selected(state.format.map_or("auto", Format::id))),
        );

    let mut grid: Vec<Node> = found[..shown].iter().map(|&i| cell(catalog, i, color, 44., 22., state.selected == Some(i))).collect();
    if found.is_empty() {
        grid.push(muted(t("Nothing by that name.", "Rien à ce nom.")));
    } else if shown < found.len() {
        grid.push(button("more", format!("{} ({})", t("Show more", "Voir plus"), found.len() - shown)).ghost());
    }
    let mut items: Vec<Node> = vec![top.into(), div().id("grid").flex_row().flex_wrap().flex_1().min_h(0.).overflow_scroll().gap(2.).px(10.).children(grid).into()];

    if let Some(i) = state.selected {
        let icon = &catalog.icons[i];
        let set = &SETS[icon.set];
        let format = state.format.unwrap_or(Format::React);
        let variants = catalog.variants(i);
        let mut detail = div()
            .flex_col()
            .flex_none()
            .gap(8.)
            .p(10.)
            .bg("surface")
            .child(
                div()
                    .flex_row()
                    .items_center()
                    .gap(12.)
                    .child(picture(catalog, i, color, 48.))
                    .child(
                        div()
                            .flex_col()
                            .flex_1()
                            .min_w(0.)
                            .child(div().text_size(14.).font_semibold().truncate().child(rich([span(icon.name.clone())])))
                            .child(muted(format!("{} · {}", set.label, set.licence)))
                            .child(div().font_mono().text_size(11.5).truncate().text_color("muted").child(rich([span(code::snippet(icon, format).code.chars().take(80).collect::<String>()).mono()]))),
                    ),
            );
        if variants.len() > 1 {
            let row: Vec<Node> = variants.iter().take(12).map(|&v| cell(catalog, v, color, 34., 20., v == i)).collect();
            detail = detail.child(div().flex_row().flex_wrap().gap(2.).children(row));
        }
        detail = detail.child(
            div()
                .flex_row()
                .flex_wrap()
                .gap(6.)
                .child(button("insert", t("Insert", "Insérer")).primary().icon("text-plus").tooltip(t("At the cursor; a second click on the icon does it too", "Au curseur ; un second clic sur l’icône le fait aussi")))
                .child(button("copy", t("Copy code", "Copier le code")).icon("copy"))
                .child(button("svg", "SVG"))
                .child(button("name", t("Name", "Nom"))),
        );
        items.push(detail.into());
    }
    let mut view = view(items);
    view.style = Some(Style::default().p(0.).gap(0.).overflow_hidden());
    view.to_json()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_of_the_grid_stays_within_what_the_ide_takes() {
        let catalog = Catalog::load();
        let selected = catalog.find("ph", "heart");
        let state = State { selected, pages: 3, ..State::default() };
        let shown = render(&catalog, &state, true, true);
        assert!(shown.len() < 2 << 20, "{} bytes", shown.len());
        serde_json::from_str::<absinthe_plugin_ui::View>(&shown).unwrap();
        assert!(shown.contains("Voir plus") && shown.contains("\"id\":\"insert\""));
    }
}
