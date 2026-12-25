# Terraform

Terraform support for Absinthe.

## Requirements

Absinthe downloads the language server (terraform-ls) itself, after asking. The commands need `terraform` on the `PATH`. The project must be trusted. Restart Absinthe after installing.

## What it does

- Completion, hover, go to definition, validation and formatting (terraform-ls). Run **init** first: provider
  schemas come from it.
- `.tf`, `.tfvars`; `#` comments; snippets (`res`, `data`, `var`, `out`, `mod`…).
- Commands: `init`, `validate`, `plan`, `fmt`.

## Limits

- `apply` and `destroy` are not offered: type them yourself.
- OpenTofu (`tofu`) is not handled.

## Project panel

A Terraform button on the tool bar opens a panel with the project's commands and its files (.tf, .tfvars).
Needs Absinthe's plugin API 1.8.
