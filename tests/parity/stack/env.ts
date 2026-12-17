import path from 'node:path';

export type Kind = 'php' | 'rust';
export type Side = 'a' | 'b';
export const SIDES: Side[] = ['a', 'b'];

const MODES: Record<string, Record<Side, Kind>> = {
    cross: { a: 'php', b: 'rust' },
    php: { a: 'php', b: 'php' },
    rust: { a: 'rust', b: 'rust' },
};

/** Side a is the reference, side b is what gets compared against it. The self modes put the same app on both. */
export function kinds(): Record<Side, Kind> {
    const mode = process.env.PARITY_MODE || 'cross';
    if (!(mode in MODES)) throw new Error(`PARITY_MODE must be one of ${Object.keys(MODES).join(', ')}`);

    return MODES[mode];
}

export const STACK_DIR = import.meta.dirname;
export const REPO_DIR = path.resolve(STACK_DIR, '../../..');
export const PG_PORT = Number(process.env.PARITY_PG_PORT || 18099);

const BASE_PORT = Number(process.env.PARITY_BASE_PORT || 18120);

export function instance(worker: number, side: Side) {
    return {
        project: `parity-w${worker}-${side}`,
        database: `parity_w${worker}_${side}`,
        port: BASE_PORT + worker * 2 + (side === 'b' ? 1 : 0),
        kind: kinds()[side],
    };
}

export type Instance = ReturnType<typeof instance>;

export const ORIGIN = 'http://hammertime.localhost';
export const HOST = 'hammertime.localhost';

/** The same value as in both compose files */
export const INTERNAL_API_SECRET = 'parity-internal-secret';
