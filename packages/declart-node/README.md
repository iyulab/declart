# @iyulab/declart

Declarative diagrams for Node.js: describe *what* to show in TOML or JSON, and the engine lays it out and returns an SVG string.
For browsers and bundlers use [`@iyulab/declart-web`](https://www.npmjs.com/package/@iyulab/declart-web).

```sh
npm install @iyulab/declart
```

```js
import { render, renderDetailed, validate, kinds, schema, limits } from '@iyulab/declart';

const declaration = `
kind = "flow"
view = "cycle"
title = "PDCA"

[[items]]
label = "Plan"

[[items]]
label = "Do"

[[items]]
label = "Check"
`;

const svg = render(declaration);                 // theme 'default'
const { warnings } = renderDetailed(declaration); // what the engine shortened or shrank
validate(declaration, { strict: true });          // throws when a label would be cut short

kinds();           // the diagram kinds
schema('flow');    // the fields a declaration of a kind may contain
limits('flow');    // how long a label can be in each slot
```

`renderJson`, `renderWithThemeToml`, `describe` (a text equivalent, for `alt`) and `themes` are also exported;
the types are in `index.d.ts`.

- Documentation and specification: <https://iyulab.github.io/declart/>
- Playground: <https://iyulab.github.io/declart/playground/index.html>
- Source and changelog: <https://github.com/iyulab/declart>

MIT License.
