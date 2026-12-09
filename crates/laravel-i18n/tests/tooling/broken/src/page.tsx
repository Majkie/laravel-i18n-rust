declare function t(key: string): string;
declare const status: string;

export const keys = [t('shop.title'), t('shop.greeting'), t('shop.items'), t(`shop.status.${status}`)];
