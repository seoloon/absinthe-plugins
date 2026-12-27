# FiveM

FiveM in Absinthe's left column, from a car on the tool bar. Needs Absinthe's plugin API 1.8. It works with the Lua
support plugin, which brings colouring and the language server.

## Resources

Every folder with an `fxmanifest.lua` (or `__resource.lua`), checked when the project opens and as files change:
missing `fx_version` or `game`, declared files that do not exist, unsafe paths, a `ui_page` left out of `files`.
Problems go to *Problems* at their line, and their number shows on the icon. Right-click a resource to open its
manifest, show it, copy `ensure name`, or restart or stop it on the server. The `+` button writes a new one.

## Native completion

**Native completion** downloads FiveM's list of natives (GTA V and CFX, about 7 000) from `runtime.fivem.net`,
writes definitions to `.fivem/natives` (ignored by Git) and points `.luarc.json` at them, keeping what you had there.
Completion, parameters and documentation then come from the Lua support plugin, and `` `hashes` ``, `+=` and the like are
no longer errors. Run it again after a game update.

## Server

**Start** runs FXServer with `+exec server.cfg`, in the folder of that file. `server.cfg` must be in the open project
(at its root, in `server-data` or `txData`, or where the setting says): the server data folder is the project.
A project that holds only mods has no **Start**: see below. The first time you choose the `FXServer`
program, which must be **outside the project**. The project must be trusted.

- **Console**, with a field to type commands; earlier ones are in the panel's menu.
- **Script errors** of the console are listed, open at their line, and go to *Problems*.
- **Players** (id, name, ping) and which resources run, asked every few seconds.
- **Auto restart:** saving code of a running resource sends `ensure` to it (after `refresh` for a manifest or a new
  resource). `.json` files and `data` folders are not watched: resources write there. Turn it off with the switch.

A server started another way (by hand, txAdmin, a service) on this computer is reached through its remote console: the
`rcon_password` of `server.cfg` is used, or the one typed from the menu (kept in the system keychain). Its console
output and errors are not readable that way. **Check again** asks it who is there.

## Limits

- A server on another machine is not reached.
- No step-by-step debugging of Lua in game, and the client's F8 console is not read.
- Natives are those of GTA V, not RedM; `.luarc.json` with comments is left as it is.
