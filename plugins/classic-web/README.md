# Classic Web

More for HTML, CSS and JavaScript, on top of what Absinthe already does (colouring, completion, diagnostics, ESLint).

## Requirements

1. [Node.js](https://nodejs.org/) on the `PATH`.
2. For Emmet: `npm install -g @olrtg/emmet-language-server`.

The project must be trusted. Restart Absinthe after installing.

## What it does

- Emmet in HTML, CSS, SCSS, JSX and TSX: `ul>li*3`, `.card`, `m10`, `df`…
- Snippets: HTML (`doc`, `form`, `picture`, `dialog`…), CSS (`reset`, `flex`, `grid`, `mq`…), JavaScript (`qs`, `ael`, `fetchj`, `debounce`…).
- Command: open the HTML page in the default browser.

## Limits

- Tab does not move between the fields of an Emmet expansion: Absinthe does not expand a server's snippets.
- No live reload.
