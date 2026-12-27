# RouteMap

The map of a project's APIs: HyperJS, axum and friends.

Who calls what, drawn from the code, in a tab among the editors. Callers on the left, APIs in the middle, external
services on the right. Needs Absinthe's plugin API 1.11.

- **Wheel** zooms, **drag** moves.
- **Click an app**: it goes in the middle with its routes, its callers and what it calls. The list under the map gives
  each route's guards (`.use(…)`) and callers, and each call; a click opens the code.
- **Broken calls**: calls to an `/api`, `/v1` or `/dl` route that does not exist.

HyperJS routes are read from the code (`new Hyper({ prefix })`, chains, `route.get(…)`, a local helper that makes
routes, mounted sub-apps); so are Next.js, axum, Express, Fastify and Hono routes. Nothing is run.

In Rust, `.nest` and `.merge` are followed across functions and files, so each route has its full address. A
`mounts` prefix in `apicity.yml` wins over the one read.

## Components

What an app serves without writing it has its own card, linked to the app that mounts it:

- **Better Auth**: the endpoints of the installed packages (`node_modules`), for itself and for each plugin the setup
  calls. A plugin shipped as its own package shows all it declares, sub-plugins left unused included.
- **Health** (`@hyper/health`): `/livez`, `/readyz`, `/healthz`.

## Several repositories

Open the folder that holds them. An `apicity.yml` there (APIcity's format: `apps`, `externals`, `links`, `ignore`)
names the apps and says what the code does not; its path is a setting. Without it, each folder with a `package.json`
or a `Cargo.toml` is an app, and usual services are recognised.

## Limits

Other HyperJS components that add routes are not listed.
A route whose path is built at run time is not seen.
