# FiveM

FiveM in Absinthe's left column, from a car on the tool bar. Needs Absinthe's plugin API 1.8. It works with the Lua
support plugin, which brings colouring and the language server.

## Resources

Every folder with an `fxmanifest.lua` (or `__resource.lua`), checked when the project opens and as files change:
missing `fx_version` or `game`, declared files that do not exist, unsafe paths, a `ui_page` left out of `files`.
Problems go to *Problems* at their line, and their number shows on the icon. Click a resource with problems to unfold
them. Right-click one to open its manifest, show it, copy `ensure name`, or restart or stop it on the server.

The `+` button writes a new resource under `resources/[local]/`.

## Server

**Start** runs FXServer with `+exec server.cfg`, in the folder of that file; its console fills the bottom of the panel.
The first time you choose the `FXServer` program, which must be **outside the project**. The project must be trusted.

A server started another way (txAdmin, a service) is reached on this computer through its remote console: set
`rcon_password` in `server.cfg`, and the same password from the panel's menu (kept in the system keychain). A server on
another machine is not reached.

## Limits

FiveM's natives are not completed: that needs per-project settings of the Lua language server, which Absinthe does not
have yet.
