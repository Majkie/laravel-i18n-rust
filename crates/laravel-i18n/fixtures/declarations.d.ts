declare module '@laravel-i18n/core' {
    interface Register {
        messages: {
            'auth.failed': Record<never, never>;
            'auth.throttle': { seconds: string | number };
            'shop.greeting': { name: string | number };
            'shop.items': { count: number };
            'shop.nested.deep.key': Record<never, never>;
            'shop.owner': { owner: string | number; store: string | number };
            'shop.quote': { name: string | number };
            'shop.ranges': { count: number };
            'shop.title': Record<never, never>;
        };
    }
}

export {};
