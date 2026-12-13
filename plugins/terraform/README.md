# Terraform

Terraform support for Absinthe.

## Requirements

1. [Terraform](https://developer.hashicorp.com/terraform/install) on the `PATH`
   (`winget install --id Hashicorp.Terraform -e`).
2. [terraform-ls](https://github.com/hashicorp/terraform-ls) (`winget install --id Hashicorp.TerraformLanguageServer -e`,
   `brew install hashicorp/tap/terraform-ls`).

The project must be trusted. Restart Absinthe after installing.

## What it does

- Completion, hover, go to definition, validation and formatting (terraform-ls). Run **init** first: provider
  schemas come from it.
- `.tf`, `.tfvars`; `#` comments; snippets (`res`, `data`, `var`, `out`, `mod`…).
- Commands: `init`, `validate`, `plan`, `fmt`.

## Limits

- `apply` and `destroy` are not offered: type them yourself.
- OpenTofu (`tofu`) is not handled.
