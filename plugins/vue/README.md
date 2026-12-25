# Vue

Vue support for Absinthe.

## Requirements

1. [Node.js](https://nodejs.org/) on the `PATH`.
2. The language server **in each project**: run **Vue: add the language server to the project** from the command
   palette, or type it yourself with your package manager:

   ```sh
   npm install -D @vue/language-server@2 typescript@5
   ```

   Then restart Absinthe. The project must be trusted.

## What it does

- Completion, hover, go to definition, rename and type errors in `.vue` files (Vue language server).
- Colouring and snippets (`vbase`, `vref`, `vcomputed`, `vprops`, `vfor`…).
- Commands: `npm run dev`, `npm run build`, and the server's installation.

## Limits

- The language server stays on version 2: version 3 needs a TypeScript bridge that only the editor can provide.
- TypeScript 5 is required (`typescript/lib`).
- In a `.ts` file, an imported `.vue` component is only typed through the `*.vue` declaration of the project.

## Project panel

A Vue button on the tool bar opens a panel with the project's commands and its files (package.json, vite.config.ts, vite.config.js, vue.config.js, tsconfig.json).
Needs Absinthe's plugin API 1.8.
