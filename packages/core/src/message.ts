export const CAPITALIZED = 1;
export const UPPER = 2;

export type Placeholder = [name: string] | [name: string, casing: typeof CAPITALIZED | typeof UPPER];

export type Template = string | (string | Placeholder)[];

export type Form = [template: Template] | [template: Template, from: number | null, to: number | null];

export interface Plural {
    w: Template;
    f: Form[];
}

export type Message = Template | Plural;

export type Group = Record<string, Message>;
