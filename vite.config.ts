import { defineConfig } from 'vite-plus';

export default defineConfig({
    test: {
        projects: ['packages/core', 'packages/vite', 'packages/react', 'packages/vue', 'packages/svelte'],
    },
    lint: {
        ignorePatterns: ['packages/*/dist/**', 'playground/**', 'target/**', '**/node_modules/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'playground/**'],
    },
});
