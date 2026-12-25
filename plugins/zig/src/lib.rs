//! Zig: the project panel (commands and project files). Everything else the plugin brings is declared.

#[path = "../../../shared/project_panel.rs"]
mod panel;

use panel::{Action, Config};

const CONFIG: Config = Config {
    actions: &[
        Action { id: "build", en: "Build the project", fr: "Compiler le projet", icon: "hammer", argv: &["zig", "build"] },
        Action { id: "build-run", en: "Build and run the project", fr: "Compiler et lancer", icon: "player-play", argv: &["zig", "build", "run"] },
        Action { id: "build-test", en: "Run the project's tests", fr: "Lancer les tests", icon: "test-pipe", argv: &["zig", "build", "test"] },
    ],
    tools: &[],
    markers: &["build.zig", "build.zig.zon"],
};
