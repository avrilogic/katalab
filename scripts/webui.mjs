// Builds the web app into the backend, as the Dockerfile does.
//   node scripts/webui.mjs        then: go build in backend/
import { spawnSync } from 'node:child_process';
import { cpSync, readdirSync, rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = new URL('..', import.meta.url);
const dist = fileURLToPath(new URL('backend/internal/platform/webui/dist/', root));
const r = spawnSync('npm run build', { cwd: new URL('webui/', root), shell: true, stdio: 'inherit' });
if (r.status !== 0) process.exit(r.status ?? 1);
for (const name of readdirSync(dist)) if (name !== '.gitkeep') rmSync(dist + name, { recursive: true });
cpSync(fileURLToPath(new URL('webui/build/', root)), dist, { recursive: true });
