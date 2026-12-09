declare function t(key: string, parameters?: Record<string, unknown>): string;
declare const owner: string;

export const keys = [
    t('shop.title'),
    t('shop.empty_state'),
    t('shop.status.paid'),
    t('shop.title.long'),
    t('cart.items', { count: 3, owner }),
];
