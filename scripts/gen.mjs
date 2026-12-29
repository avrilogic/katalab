// Writes all generated code: `npm run gen` in webui/ (npm puts buf on the
// path). Check in what changes; CI compares.
import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { mailColours } from './mail-colours.mjs';

const root = new URL('..', import.meta.url);

function run(command, { dir = '.', env = {} } = {}) {
	console.log(`> ${command}`);
	const r = spawnSync(command, { cwd: new URL(dir + '/', root), env: { ...process.env, ...env }, shell: true, stdio: 'inherit' });
	if (r.status !== 0) process.exit(r.status ?? 1);
}

// The contract: proto/ into TypeScript and the backend's language.
run('buf lint');
run('buf generate');
// The queries of each module into Go (backend/sqlc.yaml). sqlc is no tool
// in go.mod, where it would bring a hundred modules along. The first run
// builds it and takes a minute or two. It needs no C compiler, so none is
// asked for.
run('go run github.com/sqlc-dev/sqlc/cmd/sqlc@v1.31.1 generate', { dir: 'backend', env: { CGO_ENABLED: '0' } });

// The colours of the mails, from those of the web app.
const css = readFileSync(new URL('webui/src/colours.css', root), 'utf8');
writeFileSync(new URL('backend/internal/platform/paper/colours.json', root), JSON.stringify(mailColours(css), null, '\t') + '\n');
