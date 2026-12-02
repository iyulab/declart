# @iyulab/declart-web

Declarative diagrams for browsers and bundlers (Vite, webpack, Rollup): describe *what* to show in TOML or JSON, and the engine
lays it out and returns an SVG string. For Node.js use [`@iyulab/declart`](https://www.npmjs.com/package/@iyulab/declart).

```sh
npm install @iyulab/declart-web
```

```js
import { render, validate } from '@iyulab/declart-web';

const declaration = `
kind = "flow"
view = "cycle"
title = "PDCA"

[[items]]
label = "Plan"

[[items]]
label = "Do"
`;

validate(declaration); // throws with a message that names what is wrong
document.querySelector('#diagram').innerHTML = render(declaration);
```

`renderJson`, `renderWithThemeToml`, `describe` (a text equivalent, for `alt`), `themes` and `kinds` are also exported; the types
are in `index.d.ts`. The package ships a WebAssembly module — see the repository README for bundler notes.

- Documentation and specification: <https://iyulab.github.io/declart/>
- Playground: <https://iyulab.github.io/declart/playground/index.html>
- Source and changelog: <https://github.com/iyulab/declart>

MIT License.
