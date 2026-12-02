import en from '@/locales/en.json';

type Messages = typeof en;

type Path<T, Prefix extends string = ''> = {
    [K in keyof T & string]: T[K] extends string ? `${Prefix}${K}` : Path<T[K], `${Prefix}${K}.`>;
}[keyof T & string];

export type MessageKey = Path<Messages>;

// Other locales are added here; English is the source and the fallback for missing keys.
const dictionaries: Record<string, unknown> = { en };

export function t(key: MessageKey, params: Record<string, string | number> = {}): string {
    const locale = typeof document === 'undefined' ? 'en' : document.documentElement.lang;
    const message = lookup(dictionaries[locale], key) ?? lookup(en, key) ?? key;

    return message.replace(/\{(\w+)\}/g, (placeholder, name: string) => String(params[name] ?? placeholder));
}

function lookup(dictionary: unknown, key: string): string | undefined {
    let node = dictionary;

    for (const part of key.split('.')) {
        if (typeof node !== 'object' || node === null) {
            return undefined;
        }

        node = (node as Record<string, unknown>)[part];
    }

    return typeof node === 'string' ? node : undefined;
}
