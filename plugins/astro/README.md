# Astro

Astro support for Absinthe.

## Requirements

1. [Node.js](https://nodejs.org/) on the `PATH`.
2. The language server **in each project**: run **Astro: add the language server to the project** from the command
   palette, or type it yourself with your package manager:

   ```sh
   npm install -D @astrojs/language-server typescript@5
   ```

   Then restart Absinthe. The project must be trusted.

## What it does

- Completion, hover, go to definition and type errors in `.astro` files (Astro language server).
- Colouring and snippets (`apage`, `acomp`, `amap`, `apaths`…).
- Commands: `npm run dev`, `npm run build`, and the server's installation.

## Limits

- Colouring is this plugin's own: TypeScript in the frontmatter and HTML below; `{…}` expressions stay plain.

## Project panel

A Astro button on the tool bar opens a panel with the project's commands and its files (package.json, astro.config.mjs, astro.config.ts, tsconfig.json).
Needs Absinthe's plugin API 1.8.
