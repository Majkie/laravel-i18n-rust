type Rule = (n: number, mod10: number, mod100: number) => number;

const between = (value: number, from: number, to: number) => value >= from && value <= to;

const rules: [languages: string, rule: Rule][] = [
    ['az bo dz id ja jv ka km kn ko ms th tr vi zh', () => 0],
    [
        'af bn bg ca da de el en eo es et eu fa fi fo fur fy gl gu ha he hu is it ku lb ml mn mr nah nb ne nl nn no om or pa pap ps pt so sq sv sw ta te tk ur zu',
        (n) => +(n !== 1),
    ],
    ['am bh fil fr gun hi hy ln mg nso ti wa xbr', (n) => +(n !== 0 && n !== 1)],
    ['be bs hr ru sr uk', (_, d, h) => (d === 1 && h !== 11 ? 0 : between(d, 2, 4) && !between(h, 10, 19) ? 1 : 2)],
    ['cs sk', (n) => (n === 1 ? 0 : between(n, 2, 4) ? 1 : 2)],
    ['ga', (n) => (n === 1 ? 0 : n === 2 ? 1 : 2)],
    ['lt', (_, d, h) => (d === 1 && h !== 11 ? 0 : d >= 2 && !between(h, 10, 19) ? 1 : 2)],
    ['sl', (_, __, h) => (h === 1 ? 0 : h === 2 ? 1 : h === 3 || h === 4 ? 2 : 3)],
    ['mk', (_, d) => +(d !== 1)],
    ['mt', (n, _, h) => (n === 1 ? 0 : n === 0 || between(h, 2, 10) ? 1 : between(h, 11, 19) ? 2 : 3)],
    ['lv', (n, d, h) => (n === 0 ? 0 : d === 1 && h !== 11 ? 1 : 2)],
    ['pl', (n, d, h) => (n === 1 ? 0 : between(d, 2, 4) && !between(h, 12, 14) ? 1 : 2)],
    ['cy', (n) => (n === 1 ? 0 : n === 2 ? 1 : n === 8 || n === 11 ? 2 : 3)],
    ['ro', (n, _, h) => (n === 1 ? 0 : n === 0 || between(h, 1, 19) ? 1 : 2)],
    ['ar', (n, _, h) => (n === 0 ? 0 : n === 1 ? 1 : n === 2 ? 2 : between(h, 3, 10) ? 3 : between(h, 11, 99) ? 4 : 5)],
];

const byLanguage = new Map(
    rules.flatMap(([languages, rule]) => languages.split(' ').map((language): [string, Rule] => [language, rule])),
);

export function pluralIndex(locale: string, n: number): number {
    const normalized = locale.replace('-', '_');
    const rule = byLanguage.get(normalized === 'pt_BR' ? 'fr' : normalized.split('_')[0]);
    const integer = Math.trunc(n);

    return rule ? rule(n, integer % 10, integer % 100) : 0;
}
