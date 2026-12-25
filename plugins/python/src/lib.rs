//! Python: the project panel (commands and project files). Everything else the plugin brings is declared.

#[path = "../../../shared/project_panel.rs"]
mod panel;

use panel::{Action, Config};

const CONFIG: Config = Config {
    actions: &[
        Action { id: "test", en: "Run the tests (pytest)", fr: "Lancer les tests (pytest)", icon: "test-pipe", argv: &["uv", "run", "--with", "pytest", "python", "-m", "pytest"] },
        Action { id: "lint", en: "Lint the project (ruff)", fr: "Analyser le projet (ruff)", icon: "search", argv: &["uv", "tool", "run", "ruff", "check"] },
    ],
    tools: &[],
    markers: &["pyproject.toml", "requirements.txt", "uv.lock"],
};
