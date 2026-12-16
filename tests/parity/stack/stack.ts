import { execFile } from 'node:child_process';
import path from 'node:path';
import { promisify } from 'node:util';
import { type Instance, PG_PORT, REPO_DIR, STACK_DIR } from './env';

const run = promisify(execFile);

async function docker(args: string[], env: NodeJS.ProcessEnv = {}, timeout = 300_000): Promise<string> {
    try {
        const { stdout } = await run('docker', args, {
            cwd: REPO_DIR,
            env: { ...process.env, ...env },
            maxBuffer: 64 * 1024 * 1024,
            timeout,
        });

        return stdout;
    } catch (error) {
        const { stdout, stderr } = error as { stdout?: string; stderr?: string };
        throw new Error(`docker ${args.join(' ')} failed:\n${stdout ?? ''}\n${stderr ?? ''}`, { cause: error });
    }
}

async function ensureImage(image: string) {
    try {
        await docker(['image', 'inspect', image]);
    } catch {
        console.log(`pulling ${image}`);
        await docker(['pull', '-q', image], {}, 600_000);
    }
}

export interface Images {
    phpTag: string;
    rustApp: string;
    rustSsr: string;
}

async function livePhpTag(): Promise<string> {
    const response = await fetch('https://hammertime.cyou/status', { headers: { Accept: 'application/json' } });
    const { build } = (await response.json()) as { build?: string };
    if (!build || !/^[0-9a-f]{7,40}$/.test(build)) {
        throw new Error(`hammertime.cyou did not report a usable build (${build}); set PARITY_PHP_TAG`);
    }

    return build.slice(0, 7);
}

/** Works out which images to run and makes sure they exist locally */
export async function prepareImages(needs: Set<string>): Promise<Images> {
    const images: Images = { phpTag: '', rustApp: '', rustSsr: '' };

    if (needs.has('php')) {
        images.phpTag = process.env.PARITY_PHP_TAG || (await livePhpTag());
        for (const part of ['fpm', 'web', 'ssr']) {
            await ensureImage(`ghcr.io/wentthefox/sledgehammertime-${part}:sha-${images.phpTag}`);
        }
    }

    if (needs.has('rust')) {
        const tag = process.env.PARITY_RUST_TAG;
        if (tag) {
            images.rustApp = `ghcr.io/wentthefox/sledgehammertime-app:${tag}`;
            images.rustSsr = `ghcr.io/wentthefox/sledgehammertime-ssr-rusted:${tag}`;
            await ensureImage(images.rustApp);
            await ensureImage(images.rustSsr);
        } else {
            images.rustApp = 'parity.local/sledgehammertime-app:dev';
            images.rustSsr = 'parity.local/sledgehammertime-ssr-rusted:dev';
            if (!process.env.PARITY_SKIP_BUILD) {
                console.log('building the Rust images from the working tree (PARITY_RUST_TAG pulls published ones instead)');
                await docker(
                    ['buildx', 'bake', '-f', 'docker/docker-bake.hcl', '--set', '*.platform=linux/amd64', '--load'],
                    // Without a hash the sidebar has no build label, unlike production's. It is masked, so any value does.
                    { REGISTRY: 'parity.local', TAGS: 'dev', GIT_COMMIT_HASH: 'parity0', GIT_COMMIT_DATE: '2026-01-01T00:00:00Z' },
                    3_600_000,
                );
            }
        }
    }

    return images;
}

const composeEnv = (i: Instance, images: Images) => ({
    PARITY_DB: i.database,
    PARITY_PORT: String(i.port),
    PARITY_PHP_TAG: images.phpTag,
    PARITY_RUST_APP_IMAGE: images.rustApp,
    PARITY_RUST_SSR_IMAGE: images.rustSsr,
});

const compose = (i: Instance) => ['compose', '-p', i.project, '-f', path.join(STACK_DIR, `compose.${i.kind}.yml`)];
const shared = ['compose', '-f', path.join(STACK_DIR, 'compose.shared.yml')];

export async function upShared() {
    await docker([...shared, 'up', '-d', '--wait'], { PARITY_PG_PORT: String(PG_PORT) });
}

export async function upInstance(i: Instance, images: Images) {
    const env = composeEnv(i, images);
    await docker(['exec', 'parity-pg', 'createdb', '-U', 'postgres', i.database]);
    const migrate = i.kind === 'php' ? ['php', 'artisan', 'migrate', '--force'] : ['migrate', '--force'];
    await docker([...compose(i), 'run', '--rm', 'app', ...migrate], env);
    await docker([...compose(i), 'up', '-d', '--wait'], env);
    // Otherwise the first page views render in a fallback font while the webfont is still downloading
    if (i.kind === 'php') {
        await execApp(i, ['php', 'artisan', 'storage:link']);
        await execApp(i, ['php', 'artisan', 'google-fonts:fetch']);
    }
}

/** Removes what a run creates (and only that: the names are the suite's own), including leftovers of a crashed run */
export async function downAll() {
    const listed = JSON.parse(await docker(['compose', 'ls', '-a', '--format', 'json'])) as { Name: string }[];
    const projects = listed.map((p) => p.Name).filter((name) => /^parity-w\d+-[ab]$/.test(name));
    await Promise.all(
        projects.map(async (project) => {
            const label = `label=com.docker.compose.project=${project}`;
            const ids = (await docker(['ps', '-aq', '--filter', label])).split('\n').filter(Boolean);
            if (ids.length > 0) await docker(['rm', '-f', '-v', ...ids]);
        }),
    );
    await docker([...shared, 'down', '-v']);
}

/** Runs a command in the app container of an instance */
export async function execApp(i: Instance, command: string[]): Promise<string> {
    return docker(['exec', `${i.project}-app-1`, ...command]);
}

export async function flushRedis(i: Instance) {
    await docker(['exec', `${i.project}-pod-1`, 'redis-cli', 'flushall']);
}
