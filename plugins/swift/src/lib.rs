//! Swift: the project panel (commands and project files). Everything else the plugin brings is declared.

#[path = "../../../shared/project_panel.rs"]
mod panel;

use panel::{Action, Config};

const CONFIG: Config = Config {
    actions: &[
        Action { id: "build", en: "Build package", fr: "Compiler le paquet", icon: "hammer", argv: &["swift", "build", "--package-path", "."] },
        Action { id: "build-release", en: "Build package (release)", fr: "Compiler (release)", icon: "hammer", argv: &["swift", "build", "--configuration", "release", "--package-path", "."] },
        Action { id: "test", en: "Test package", fr: "Tester le paquet", icon: "test-pipe", argv: &["swift", "test", "--package-path", "."] },
        Action { id: "run", en: "Run package", fr: "Lancer le paquet", icon: "player-play", argv: &["swift", "run", "--package-path", "."] },
        Action { id: "resolve", en: "Resolve package dependencies", fr: "Résoudre les dépendances", icon: "package", argv: &["swift", "package", "--package-path", ".", "resolve"] },
        Action { id: "clean", en: "Clean package build", fr: "Nettoyer", icon: "trash", argv: &["swift", "package", "--package-path", ".", "clean"] },
    ],
    tools: &[],
    markers: &["Package.swift"],
};
