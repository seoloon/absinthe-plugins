//! Terraform: the project panel (commands and project files). Everything else the plugin brings is declared.

#[path = "../../../shared/project_panel.rs"]
mod panel;

use panel::{Action, Config};

const CONFIG: Config = Config {
    actions: &[
        Action { id: "init", en: "Init", fr: "Initialiser (init)", icon: "download", argv: &["terraform", "init"] },
        Action { id: "validate", en: "Validate", fr: "Valider (validate)", icon: "search", argv: &["terraform", "validate"] },
        Action { id: "plan", en: "Plan", fr: "Prévoir les changements (plan)", icon: "settings", argv: &["terraform", "plan"] },
    ],
    tools: &[],
    markers: &[".tf", ".tfvars"],
};
