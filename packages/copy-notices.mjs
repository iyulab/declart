// Puts the licence texts of the repository root into an npm package before it is packed (each package's `prepack`).
// npm packs only what lies inside the package directory, so the root files never reached a consumer.
//   node ../copy-notices.mjs             LICENSE
//   node ../copy-notices.mjs --renderer  also the notices of what the compiled renderer bundles (crates, font)
import { copyFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const files = { LICENSE: 'LICENSE' };
if (process.argv.includes('--renderer')) {
  files['THIRD-PARTY-NOTICES.md'] = 'THIRD-PARTY-NOTICES.md';
  files['OFL.txt'] = 'crates/declart-core/assets/fonts/OFL.txt';
}
for (const [name, from] of Object.entries(files)) copyFileSync(resolve(root, from), resolve(process.cwd(), name));
