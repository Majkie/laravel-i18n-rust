import { CAPITALIZED, type Form, type Message, type Placeholder, type Template, UPPER } from './message.ts';

const placeholderPattern = /:([A-Za-z_][A-Za-z0-9_]*)/g;

export function compile(source: string): Message {
    if (!source.includes('|')) {
        return template(source);
    }

    return { w: template(source), f: source.split('|').map(form) };
}

export function placeholders(source: string): string[] {
    return [...source.matchAll(placeholderPattern)].map(([, token]) => placeholder(token)[0]);
}

export function isPlural(source: string): boolean {
    return source.includes('|');
}

function form(source: string): Form {
    const trimmed = source.trim();
    const match = /^[{[]([^{}[\]]*)[}\]]/.exec(trimmed);
    if (!match) {
        return [template(trimmed)];
    }

    const body = template(trimmed.slice(match[0].length).trim());
    const bounds = range(match[1]);

    return bounds ? [body, ...bounds] : [body];
}

function range(condition: string): [number | null, number | null] | null {
    const bound = (value: string) => (value.trim() === '*' ? null : number(value));
    const comma = condition.indexOf(',');

    if (comma === -1) {
        const exact = number(condition);
        return exact === undefined ? null : [exact, exact];
    }

    const from = bound(condition.slice(0, comma));
    const to = bound(condition.slice(comma + 1));

    return from === undefined || to === undefined ? null : [from, to];
}

function number(value: string): number | undefined {
    const trimmed = value.trim();
    return /^[+-]?(\d+\.?\d*|\.\d+)(e[+-]?\d+)?$/i.test(trimmed) ? Number(trimmed) : undefined;
}

function template(source: string): Template {
    const segments: (string | Placeholder)[] = [];
    let offset = 0;

    for (const match of source.matchAll(placeholderPattern)) {
        if (match.index > offset) {
            segments.push(source.slice(offset, match.index));
        }
        segments.push(placeholder(match[1]));
        offset = match.index + match[0].length;
    }

    if (segments.length === 0) {
        return source;
    }
    if (offset < source.length) {
        segments.push(source.slice(offset));
    }

    return segments;
}

function placeholder(token: string): Placeholder {
    if (!/[a-z]/.test(token) && /[A-Z]/.test(token)) {
        return [token.toLowerCase(), UPPER];
    }
    if (/^[A-Z]/.test(token)) {
        return [token[0].toLowerCase() + token.slice(1), CAPITALIZED];
    }

    return [token];
}
