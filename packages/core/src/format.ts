import { type Form, type Message, type Placeholder, type Template, UPPER } from './message.ts';
import { pluralIndex } from './plural.ts';
import type { Params } from './types.ts';

const numberPattern = /^[+-]?(\d+\.?\d*|\.\d+)(e[+-]?\d+)?$/i;

export function format(message: Message, locale: string, params: Params = {}): string {
    if (typeof message === 'string' || Array.isArray(message)) {
        return render(message, params);
    }

    const count = numeric(params.count);
    if (count === undefined) {
        return render(message.w, params);
    }

    const form =
        message.f.find((form) => matches(form, count)) ?? message.f[pluralIndex(locale, count)] ?? message.f[0];

    return render(form[0], params);
}

function matches([, from, to]: Form, count: number): boolean {
    return from !== undefined && (from === null || count >= from) && (to === null || to === undefined || count <= to);
}

function render(template: Template, params: Params): string {
    if (typeof template === 'string') {
        return template;
    }

    let output = '';
    for (const segment of template) {
        output += typeof segment === 'string' ? segment : replace(segment, params);
    }

    return output;
}

function replace([name, casing]: Placeholder, params: Params): string {
    const value = params[name];
    const text = value === undefined ? name : String(value);
    const cased = casing === UPPER ? text.toUpperCase() : casing ? capitalize(text) : text;

    return value === undefined ? ':' + cased : cased;
}

function capitalize(text: string): string {
    const [first = '', ...rest] = text;
    return first.toUpperCase() + rest.join('');
}

function numeric(value: string | number | undefined): number | undefined {
    if (typeof value === 'number') {
        return value;
    }
    const text = value?.trim() ?? '';

    return numberPattern.test(text) ? Number(text) : undefined;
}
