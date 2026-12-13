# Lua

Lua support for Absinthe.

## Requirements

1. [lua-language-server](https://luals.github.io/) on the `PATH` (`winget install --id LuaLS.lua-language-server -e`,
   `brew install lua-language-server`).
2. To run files, `lua` on the `PATH`.

The project must be trusted. Restart Absinthe after installing.

## What it does

- Completion, hover, go to definition, rename, diagnostics and formatting (lua-language-server).
- `.lua`; `--` comments; snippets (`lfn`, `fori`, `forp`, `mod`, `req`…).
- Command: run the current file.

## Limits

- Globals of a host program (Neovim, Love2D, game engines) are declared in the project's `.luarc.json`.
