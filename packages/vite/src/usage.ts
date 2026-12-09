const literal = /(["'`])([\w-]+(?:\.[\w-]+)+)\1/g;
const dynamic = /`([\w-]+\.[\w.-]*)\$\{/g;

export interface Usage {
    keys: string[];
    dynamic: string[];
}

export function scan(code: string, known: Set<string>): Usage {
    return {
        keys: [...code.matchAll(literal)].map((match) => match[2]).filter((key) => known.has(key)),
        dynamic: [...code.matchAll(dynamic)].map((match) => match[1]),
    };
}

export function groupOf(key: string): string {
    return key.slice(0, key.indexOf('.'));
}
