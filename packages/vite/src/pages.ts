import { relative, sep } from 'node:path';
import { groupOf } from './usage.ts';

export interface ModuleGraph {
    ids(): Iterable<string>;
    imports(id: string): string[];
    isEntry(id: string): boolean;
}

export interface PageMap {
    pages: Record<string, string[]>;
    shared: string[];
}

export function pageMap(graph: ModuleGraph, usage: Map<string, Set<string>>, pagesDirectory: string): PageMap {
    const visited = new Set<string>();
    const ids = [...graph.ids()];
    const prefix = pagesDirectory + sep;

    const groups = (start: string[]): string[] => {
        const seen = new Set<string>();
        const found = new Set<string>();
        const stack = [...start];
        while (stack.length > 0) {
            const id = stack.pop()!;
            if (seen.has(id)) {
                continue;
            }
            seen.add(id);
            visited.add(id);
            usage.get(id)?.forEach((key) => found.add(groupOf(key)));
            stack.push(...graph.imports(id));
        }
        return [...found].sort();
    };

    const pages: Record<string, string[]> = {};
    for (const id of ids.filter((id) => id.startsWith(prefix))) {
        const name = relative(pagesDirectory, id)
            .replace(/\.[^.]+$/, '')
            .split(sep)
            .join('/');
        pages[name] = groups([id]);
    }

    const shared = new Set(groups(ids.filter((id) => graph.isEntry(id) && !id.startsWith(prefix))));
    for (const [id, keys] of usage) {
        if (!visited.has(id)) {
            keys.forEach((key) => shared.add(groupOf(key)));
        }
    }

    return { pages, shared: [...shared].sort() };
}
