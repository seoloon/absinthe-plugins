# Svelte

Svelte support for Absinthe.

## Requirements

1. [Node.js](https://nodejs.org/) on the `PATH`.
2. The language server **in each project**: run **Svelte: add the language server to the project** from the command
   palette, or type it yourself with your package manager:

   ```sh
   npm install -D svelte-language-server typescript@5
   ```

   Then restart Absinthe. The project must be trusted.

## What it does

- Completion, hover, go to definition, rename and type errors in `.svelte` files (Svelte language server).
- Colouring and snippets (`sbase`, `sstate`, `sprops`, `seach`…).
- Commands: `npm run dev`, `npm run build`, and the server's installation.

## Limits

- In a `.ts` file, changes of a `.svelte` file are seen as your TypeScript setup sees them.

## Project panel

A Svelte button on the tool bar opens a panel with the project's commands and its files (package.json, svelte.config.js, vite.config.ts, vite.config.js).
Needs Absinthe's plugin API 1.8.
