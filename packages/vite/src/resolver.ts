import MagicString from 'magic-string';
import { ENTRY } from './modules.ts';

interface Node {
    type: string;
    start: number;
    end: number;
    [key: string]: unknown;
}

export function wrapResolver(code: string, program: unknown): MagicString | null {
    const call = find(program, isInertiaApp);
    const options = (call?.arguments as Node[] | undefined)?.[0];
    const resolve = options?.type === 'ObjectExpression' ? (options.properties as Node[]).find(isResolve) : undefined;
    if (!resolve) {
        return null;
    }

    const value = resolve.value as Node;
    const output = new MagicString(code);
    output.prepend(`import __i18n from '${ENTRY}';\n`);
    if (resolve.shorthand) {
        output.appendLeft(value.end, ': __i18n.resolver(resolve)');
    } else {
        output.appendLeft(value.start, '__i18n.resolver(').appendRight(value.end, ')');
    }

    return output;
}

function isInertiaApp(node: Node): boolean {
    const callee = node.callee as Node | undefined;
    return (
        node.type === 'CallExpression' &&
        (callee?.name === 'createInertiaApp' || (callee?.property as Node | undefined)?.name === 'createInertiaApp')
    );
}

function isResolve(node: Node): boolean {
    const key = node.key as Node | undefined;
    return node.type === 'Property' && (key?.name === 'resolve' || key?.value === 'resolve');
}

function find(value: unknown, predicate: (node: Node) => boolean): Node | null {
    if (Array.isArray(value)) {
        for (const item of value) {
            const found = find(item, predicate);
            if (found) {
                return found;
            }
        }
        return null;
    }
    if (typeof value !== 'object' || value === null) {
        return null;
    }

    const node = value as Node;
    if (typeof node.type === 'string' && predicate(node)) {
        return node;
    }
    for (const key in node) {
        const found = key === 'type' ? null : find(node[key], predicate);
        if (found) {
            return found;
        }
    }

    return null;
}
