# Absinthe official plugin catalogue

This public repository contains the official personal plugins developed by the
author of [Absinthe](https://github.com/seoloon/absintheIDE). It is not a public
community catalogue: only the author publishes here.

The catalogue itself is a static, signed pair: Absinthe downloads `index.json`
and `index.json.minisig` over HTTPS when the source is made reachable, verifies
the signature with the pinned public key, and then verifies every package
SHA-256 before installation.

## Repository layout

- `index.json` — the catalogue; `"theme": true` marks what Absinthe lists under Themes.
- `index.json.minisig` — Minisign signature for `index.json`.
- `minisign.pub` — public key for the catalogue; the private key is never stored here.
- `wit/absinthe-plugin.wit` — the pinned plugin interface used to build plugins from this repository.
- `plugins/` — the sources of the plugins: languages, panels, commands.
- `themes/` — the sources of the themes: a plugin that brings colors and nothing else.
- `publish.ps1` — local publishing workflow.

The public index URL used by the Absinthe integration is:

`https://raw.githubusercontent.com/seoloon/absinthe-plugins/main/index.json`

## Building against the IDE

A plugin with a panel writes its views with the `absinthe-plugin-ui` crate of the IDE's repository, taken from a
checkout beside this one (`../AbsintheIDE`). The panel elements are described in the IDE's plugin guide.

## Publishing a plugin

`.\publish-all.ps1` publishes everything whose version is not in `index.json` yet, asks for the password once and
pushes (`-DryRun` only builds and packs). The rest of this section is about one plugin.

Keep the private key and password in `D:\DEV\_release-keys`:

- `absinthe-plugins.key`
- `absinthe-plugins.password`

From this repository, run:

```powershell
.\publish.ps1 .\plugins\name
.\publish.ps1 .\themes\name
```

For Rust/WASM plugins with a `Cargo.toml`, the script first rebuilds the
`wasm32-wasip2` component and copies it to the path declared by `wasm` in the
manifest. It then packs and validates the plugin with Absinthe's
`absinthe-plugin` tool, creates a GitHub Release asset tagged `<id>-<version>`,
adds the asset to `index.json`, signs the index, and commits the index changes.
It never stores
the private key in the repository and does not use CI secrets. GitHub access is
required to publish releases and push the signed index.

Publishing requires `gh auth login` and a clean, pushable checkout. Review the
generated index and commit before pushing. The script does not push automatically.

## Key rotation

The public key is pinned in Absinthe releases. Rotating the key requires a
coordinated Absinthe release that changes the pinned key, so do not replace the
key files casually.
