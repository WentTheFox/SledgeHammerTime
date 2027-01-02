import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { execSync } from 'node:child_process';
import { resolve } from 'node:path';
import viteImagemin from '@wentthefox-forks/vite-plugin-imagemin';
import sharp from 'sharp';
import { defineConfig, lazyPlugins } from 'vite-plus';

const tryExec = (command: string): string | null => {
    try {
        return (
            execSync(command, { stdio: ['ignore', 'pipe', 'ignore'] })
                .toString()
                .trim() || null
        );
    } catch {
        return null;
    }
};

// AVIF and WebP copies of every PNG, which HtOptimizedImage offers to the browsers that support them
const toWebp = (buffer: Buffer) => sharp(buffer).webp({ quality: 80, lossless: false }).toBuffer();
const toAvif = (buffer: Buffer) =>
    sharp(buffer).avif({ quality: 60, lossless: false, effort: 4, chromaSubsampling: '4:2:0' }).toBuffer();

// The container build has no git history, so CI passes these in (`unknown` is the bake default)
const fromEnv = (name: string) => (process.env[name] && process.env[name] !== 'unknown' ? process.env[name] : null);
const gitCommitHash = fromEnv('GIT_COMMIT_HASH') ?? tryExec('git rev-parse --short HEAD');
const gitCommitDate = fromEnv('GIT_COMMIT_DATE') ?? tryExec('git log -1 --format=%cI');

export default defineConfig({
    define: {
        __GIT_COMMIT_HASH__: JSON.stringify(gitCommitHash),
        __GIT_COMMIT_DATE__: JSON.stringify(gitCommitDate),
    },
    lint: {
        ignorePatterns: [
            'public/**',
            'bootstrap/ssr/**',
            'storage/**',
            'target/**',
            'resources/js/ziggy/**',
            'resources/js/types/routes.d.ts',
            // The type-aware linter cannot resolve a .vue import, which `vue-tsc --noEmit` checks
            'resources/js/pages/Design/DesignEditor.test.ts',
        ],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
        overrides: [
            // Ported from the PHP app, whose tests await synchronous calls and whose composables hand out methods
            { files: ['resources/js/**/*.test.ts'], rules: { 'typescript/await-thenable': 'off' } },
            { files: ['resources/js/composables/useLocalSettings.ts'], rules: { 'typescript/unbound-method': 'off' } },
        ],
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        // The route files are generated (`UPDATE_ZIGGY=1 cargo test --test ziggy`) and compared byte for byte by a test
        ignorePatterns: ['**/*.md', 'resources/views/**', 'resources/js/ziggy/**', 'resources/js/types/routes.d.ts'],
    },
    resolve: {
        alias: { '@img': resolve(import.meta.dirname, 'resources/img') },
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        vue(),
        tailwindcss(),
        wgslVitePlugin(),
        viteImagemin({
            skipIfLarger: false,
            plugins: { bypass: () => [] },
            makeWebp: { plugins: { png: toWebp }, skipIfLargerThan: false },
            makeAvif: { plugins: { png: toAvif }, skipIfLargerThan: false },
        }),
    ]),
    test: {
        include: ['resources/js/**/*.test.ts'],
        setupFiles: ['./resources/js/test-setup.ts'],
    },
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
