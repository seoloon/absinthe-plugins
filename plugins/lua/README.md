# Lua

Lua support for Absinthe.

## Requirements

Absinthe downloads the language server (lua-language-server) itself, after asking: nothing to install. The project must be trusted. Restart Absinthe after installing.

## What it does

- Completion, hover, go to definition, rename, diagnostics and formatting (lua-language-server).
- `.lua`; `--` comments; snippets (`lfn`, `fori`, `forp`, `mod`, `req`…).
- Command: run the current file.

## Limits

- Globals of a host program (Neovim, Love2D, game engines) are declared in the project's `.luarc.json`.
