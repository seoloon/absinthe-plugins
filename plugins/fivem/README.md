# FiveM Resource Tools

Small FiveM workflow tools for AbsintheIDE. The plugin works with the existing Lua support and does not replace its Lua language server.

## Features

- Lua snippets for `fxmanifest.lua`, client/server events, threads, commands, exports, callbacks and NUI callbacks.
- **FiveM Resources** panel: finds resources in the open project, checks statically declared manifest paths, and creates a framework-agnostic starter resource.
- **FiveM: check the current resource** command in the command palette and Lua editor menu.

The checker verifies literal paths in `client_script(s)`, `server_script(s)`, `shared_script(s)`, `files` and `ui_page`. It skips globs and expressions that cannot be resolved without executing the manifest. For a local `ui_page`, it also checks that the page appears in `files`.

The scaffold is created under `resources/[local]/<name>/` and contains an `fxmanifest.lua`, `shared/config.lua`, `client/main.lua` and `server/main.lua`. It refuses to overwrite an existing resource. The project read and write permissions are used only for the panel's resource scan and scaffold operation.

## FiveM language intelligence

Lua syntax colouring and the Lua language server come from the separate Lua support plugin. This plugin adds workflow tools and snippets; it does not yet configure FiveM native definitions or CfxLua parsing in LuaLS. That needs project-specific LuaLS settings support in AbsintheIDE.

## Use

Open **FiveM Resources** from the panel list, scan the workspace, inspect a resource, or enter a name and create a starter resource. To check the resource containing the active Lua file, run **FiveM: check the current resource**.
