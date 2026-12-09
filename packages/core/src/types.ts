export interface Register {}

export type Params = Record<string, string | number>;

type Registered = Register extends { messages: infer M extends Record<string, object> } ? M : null;

export type Messages = Registered extends null ? Record<string, Params> : Registered;

export type Key = Extract<keyof Messages, string>;

export type Args<K extends Key> = Registered extends null
    ? [params?: Params]
    : [keyof Messages[K]] extends [never]
      ? []
      : [params: Messages[K]];

export interface SharedLocale {
    locale: string;
    fallback: string;
    available: string[];
}
