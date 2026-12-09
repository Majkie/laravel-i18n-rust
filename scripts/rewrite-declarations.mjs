import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const directory = process.argv[2];

for (const name of readdirSync(directory, { recursive: true })) {
    if (!name.endsWith('.d.ts')) {
        continue;
    }
    const path = join(directory, name);
    const source = readFileSync(path, 'utf8');
    const rewritten = source.replace(/(from\s+['"]\.{1,2}\/[^'"]+)\.ts(['"])/g, '$1.js$2');
    if (rewritten !== source) {
        writeFileSync(path, rewritten);
    }
}
