# Pictorium

Lucide, Tabler, Phosphor, Heroicons, Material Symbols and Radix icons in one panel: 35,000 icons, about 14,000 once their
variants are folded together, searched as you type, and written into your code.

## Use

- **Search** in English or French (`heart`, `flèche gauche`, `réglages`); typos are forgiven when nothing matches.
  Enter writes the best match.
- **Tabs** keep one set or all of them.
- **Click** an icon to see it, with its variants (filled, bold, sizes…). **Click it again**, or *Insert*, to write it
  at the cursor. Right click: copy the code, the SVG or the name.
- **Format**: *Automatic* follows the open file and its `package.json` (React, Vue, Svelte, else SVG).

A component comes with its `import`. When its package is not in `package.json`, Pictorium asks, then installs it in a
terminal with the manager your lockfile names (bun, pnpm, yarn or npm). This needs a trusted project.

| Set | React | Vue | Svelte |
|-----|:-----:|:---:|:------:|
| Lucide, Tabler, Phosphor | component | component | component |
| Heroicons | component | component | SVG |
| Radix | component | SVG | SVG |
| Material Symbols | SVG | SVG | SVG |

Astro, HTML and other files get the SVG.

## Data

The icons are packed in the plugin from [Iconify](https://iconify.design): nothing is downloaded while you use it.
`python tools/build_data.py` takes their newer versions. Licences: Lucide ISC; Tabler, Phosphor, Heroicons and Radix
MIT; Material Symbols Apache 2.0.

Component names follow each library's naming rule: an icon renamed by its library may need its name fixed by hand, and
a version of the library older than the plugin's data may not have the newest icons.
