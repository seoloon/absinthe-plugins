//! The six sets, packed in the plugin, and the search.

use std::collections::HashMap;
use std::io::Read as _;

pub struct Set {
    pub id: &'static str,
    pub label: &'static str,
    pub licence: &'static str,
    /// The size of an icon that says none.
    side: (u16, u16),
    data: &'static [u8],
}

macro_rules! set {
    ($id:literal, $label:literal, $licence:literal, $w:literal) => {
        Set { id: $id, label: $label, licence: $licence, side: ($w, $w), data: include_bytes!(concat!("../data/", $id, ".gz")) }
    };
}

pub const SETS: [Set; 6] = [
    set!("lucide", "Lucide", "ISC", 24),
    set!("tabler", "Tabler", "MIT", 24),
    set!("ph", "Phosphor", "MIT", 256),
    set!("heroicons", "Heroicons", "MIT", 24),
    set!("material-symbols", "Material", "Apache 2.0", 24),
    set!("radix-icons", "Radix", "MIT", 15),
];

pub const LUCIDE: usize = 0;
pub const TABLER: usize = 1;
pub const PHOSPHOR: usize = 2;
pub const HEROICONS: usize = 3;
pub const MATERIAL: usize = 4;
pub const RADIX: usize = 5;

pub struct Icon {
    pub set: usize,
    pub name: String,
    pub body: String,
    pub side: (u16, u16),
}

/// The name without what makes a variant of it (`-filled`, `-bold`, `-rounded`…).
pub fn base(set: usize, name: &str) -> &str {
    let endings: &[&str] = match set {
        TABLER | RADIX => &["-filled"],
        PHOSPHOR => &["-thin", "-light", "-bold", "-fill", "-duotone"],
        HEROICONS => &["-16-solid", "-20-solid", "-solid"],
        MATERIAL => &["-rounded", "-sharp", "-outline"],
        _ => &[],
    };
    let mut at = name;
    while let Some(shorter) = endings.iter().find_map(|e| at.strip_suffix(e)) {
        at = shorter;
    }
    at
}

impl Icon {
    pub fn svg(&self, color: &str, pixels: u16) -> String {
        let (w, h) = self.side;
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{pixels}" height="{pixels}" viewBox="0 0 {w} {h}">{}</svg>"#, self.body.replace("currentColor", color))
    }
}

pub struct Catalog {
    pub icons: Vec<Icon>,
    /// One icon for each `(set, base)`: what the grid shows. The plainest of its variants.
    shown: Vec<usize>,
    variants: HashMap<(usize, String), Vec<usize>>,
}

impl Catalog {
    pub fn load() -> Self {
        let mut icons = Vec::new();
        for (set, s) in SETS.iter().enumerate() {
            let mut text = String::new();
            // Packed at build time: a failure would be ours, and the set is left empty.
            let _ = flate2::read::GzDecoder::new(s.data).read_to_string(&mut text);
            for line in text.lines() {
                let Some((name, rest)) = line.split_once('\t') else { continue };
                let (side, body) = match rest.split_once('\t') {
                    Some((size, body)) => {
                        let mut n = size.split(' ').filter_map(|v| v.parse().ok());
                        ((n.next().unwrap_or(s.side.0), n.next().unwrap_or(s.side.1)), body)
                    }
                    None => (s.side, rest),
                };
                icons.push(Icon { set, name: name.into(), body: body.into(), side });
            }
        }
        let mut variants: HashMap<(usize, String), Vec<usize>> = HashMap::new();
        for (i, icon) in icons.iter().enumerate() {
            variants.entry((icon.set, base(icon.set, &icon.name).to_string())).or_default().push(i);
        }
        for all in variants.values_mut() {
            all.sort_by_key(|&i| (icons[i].name.len(), icons[i].name.clone()));
        }
        let mut shown: Vec<usize> = variants.values().map(|v| v[0]).collect();
        shown.sort_by(|&a, &b| icons[a].name.cmp(&icons[b].name).then(icons[a].set.cmp(&icons[b].set)));
        Self { icons, shown, variants }
    }

    pub fn variants(&self, icon: usize) -> &[usize] {
        let i = &self.icons[icon];
        self.variants.get(&(i.set, base(i.set, &i.name).to_string())).map_or(&[], Vec::as_slice)
    }

    pub fn find(&self, set: &str, name: &str) -> Option<usize> {
        let set = SETS.iter().position(|s| s.id == set)?;
        self.icons.iter().position(|i| i.set == set && i.name == name)
    }

    /// The icons of `set` (all when `None`) for `query`, the best first.
    pub fn search(&self, query: &str, set: Option<usize>) -> Vec<usize> {
        let words = words(query);
        let chosen = self.shown.iter().copied().filter(|&i| set.is_none_or(|s| self.icons[i].set == s));
        if words.is_empty() {
            return chosen.collect();
        }
        let ranked = |loose: bool| -> Vec<(u32, usize, usize)> {
            chosen.clone().filter_map(|i| {
                let name = base(self.icons[i].set, &self.icons[i].name);
                // Every word must be found: the worst one ranks the icon.
                let rank = words.iter().try_fold(0, |worst, alternatives| {
                    alternatives.iter().enumerate().filter_map(|(n, w)| rank(name, w, loose).map(|r| r * 2 + u32::from(n > 0))).min().map(|r| r.max(worst))
                })?;
                Some((rank, name.len(), i))
            }).collect()
        };
        let mut found = ranked(false);
        if found.is_empty() {
            found = ranked(true);
        }
        found.sort_unstable();
        found.into_iter().map(|f| f.2).collect()
    }
}

/// How well `word` is found in `name`, the lower the better.
fn rank(name: &str, word: &str, loose: bool) -> Option<u32> {
    if name == word {
        return Some(0);
    }
    let mut parts = name.split('-');
    if parts.clone().next() == Some(word) {
        return Some(1);
    }
    if parts.clone().any(|p| p == word) {
        return Some(2);
    }
    if parts.any(|p| p.starts_with(word)) {
        return Some(3);
    }
    if name.contains(word) {
        return Some(4);
    }
    // A typo or an abbreviation: the letters in order (`stgs` → `settings`).
    let mut letters = name.chars();
    (loose && word.len() > 2 && word.chars().all(|c| letters.any(|n| n == c))).then_some(5)
}

/// The words asked for, each with what else it may be called.
fn words(query: &str) -> Vec<Vec<String>> {
    const ALSO: &[(&str, &str)] = &[
        ("maison", "home house"), ("accueil", "home house"), ("home", "house"), ("coeur", "heart"), ("étoile", "star"), ("etoile", "star"),
        ("utilisateur", "user person"), ("user", "person"), ("personne", "person user"), ("réglages", "settings cog gear"), ("reglages", "settings cog gear"), ("settings", "cog gear"), ("gear", "cog settings"),
        ("recherche", "search magnifying"), ("loupe", "search magnifying zoom"), ("search", "magnifying"), ("corbeille", "trash delete"), ("poubelle", "trash delete"), ("trash", "delete bin"), ("supprimer", "trash delete"),
        ("fichier", "file"), ("dossier", "folder"), ("courriel", "mail envelope"), ("mail", "envelope"), ("cadenas", "lock"), ("clé", "key"), ("cle", "key"), ("flèche", "arrow"), ("fleche", "arrow"),
        ("fermer", "close x cross"), ("close", "x cross"), ("ajouter", "plus add"), ("add", "plus"), ("modifier", "edit pencil pen"), ("edit", "pencil pen"), ("télécharger", "download"), ("telecharger", "download"),
        ("cloche", "bell notification"), ("horloge", "clock time"), ("calendrier", "calendar"), ("image", "photo picture"), ("caméra", "camera"), ("jeu", "game gamepad"), ("panier", "cart basket"),
        ("carte", "map card"), ("lien", "link"), ("copier", "copy clipboard"), ("avertissement", "warning alert triangle"), ("oeil", "eye"), ("téléphone", "phone"), ("globe", "world earth"),
    ];
    query.to_lowercase().split([' ', '-', '_']).filter(|w| !w.is_empty()).map(|w| {
        let mut all = vec![w.to_string()];
        all.extend(ALSO.iter().filter(|a| a.0 == w).flat_map(|a| a.1.split(' ').map(str::to_string)));
        all
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_set_is_there_and_the_best_match_comes_first() {
        let c = Catalog::load();
        for (s, set) in SETS.iter().enumerate() {
            assert!(c.icons.iter().filter(|i| i.set == s).count() > 300, "{}", set.label);
        }
        let first = |q: &str, s| c.search(q, s).first().map(|&i| c.icons[i].name.clone()).unwrap_or_default();
        assert_eq!(first("heart", Some(LUCIDE)), "heart");
        assert_eq!(first("coeur", Some(TABLER)), "heart");
        assert!(first("maison", Some(PHOSPHOR)).starts_with("house"));
        assert_eq!(first("arrow left", Some(LUCIDE)), "arrow-left");
        assert!(!c.search("sttngs", Some(LUCIDE)).is_empty());
        // One cell for a heart and its variants.
        let heart = c.find("ph", "heart").unwrap();
        assert!(c.variants(heart).len() >= 6);
        assert_eq!(c.search("heart", Some(PHOSPHOR)).iter().filter(|&&i| base(PHOSPHOR, &c.icons[i].name) == "heart").count(), 1);
        assert!(c.icons[heart].svg("#fff", 24).contains("viewBox=\"0 0 256 256\""));
    }
}
