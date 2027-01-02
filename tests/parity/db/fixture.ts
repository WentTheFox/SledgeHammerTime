/**
 * The dataset both apps are seeded with, independent of either schema. Dates are relative to NOW, the instant the run
 * started, which is also what the browsers' clocks are pinned to.
 */
export const NOW = new Date(process.env.PARITY_NOW ?? Date.now());

const daysAgo = (days: number) => new Date(NOW.getTime() - days * 86_400_000);
const day = (days: number) => daysAgo(days).toISOString().slice(0, 10);
const uuid = (group: string, n: number) => `00000000-0000-4000-${group}-${String(n).padStart(12, '0')}`;

export const BOT_SECRET = 'parity-bot-secret';
export const CROWDIN_PROJECT_ID = 1;
/** User number of the account the bot token belongs to; its UUID is APP_CONSOLE_USER_UUID in compose.php.yml */
export const CONSOLE_USER = 999;

export interface DiscordAccount {
    id: string;
    name: string;
    displayName: string | null;
    discriminator: string;
}

export interface Person {
    user: number;
    name: string;
    discord: DiscordAccount[];
    crowdin?: { id: number; username: string; fullName: string };
}

const discord = (n: number, name: string, displayName: string | null): DiscordAccount => ({
    id: `2000000000000000${String(n).padStart(2, '0')}`,
    name,
    displayName,
    discriminator: '0',
});

export const people = {
    plain: { user: 1, name: 'Parity Pat', discord: [discord(1, 'paritypat', 'Parity Pat')] },
    multi: {
        user: 2,
        name: 'Multi Morgan',
        discord: [discord(2, 'multimorgan', 'Multi Morgan'), discord(3, 'morgan_alt', 'Morgan Alt')],
    },
    translator: {
        user: 3,
        name: 'Translating Toby',
        discord: [discord(4, 'translatingtoby', 'Translating Toby')],
        crowdin: { id: 5001, username: 'tobytranslates', fullName: 'Toby Translates' },
    },
    keys: { user: 4, name: 'Keyholder Kim', discord: [discord(5, 'keyholderkim', 'Keyholder Kim')] },
} satisfies Record<string, Person>;

export type PersonKey = keyof typeof people;

export const settings = [
    { discordId: people.multi.discord[0].id, setting: 'timezone', value: 'Europe/Budapest' },
    { discordId: people.multi.discord[0].id, setting: 'format', value: 'f' },
    { discordId: people.multi.discord[0].id, setting: 'header', value: false },
    { discordId: people.multi.discord[0].id, setting: 'ephemeral', value: false },
];

export const apiKeys = [
    {
        id: 2,
        user: people.keys.user,
        discordId: people.keys.discord[0].id,
        name: 'Home server',
        scopes: ['timestamps:create'],
        created: daysAgo(40),
        expires: daysAgo(-50) as Date | null,
    },
    {
        id: 3,
        user: people.keys.user,
        discordId: people.keys.discord[0].id,
        name: 'Calendar sync',
        scopes: ['timestamps:create', 'settings:read'],
        created: daysAgo(10),
        expires: null as Date | null,
    },
    {
        id: 4,
        user: people.keys.user,
        discordId: people.keys.discord[0].id,
        name: 'Old key',
        scopes: ['settings:read'],
        created: daysAgo(100),
        expires: daysAgo(3) as Date | null,
    },
];

export const githubUsers = [
    { id: 42424242, login: 'paritykev', name: 'Kevin', user: people.translator.user as number | null },
];

export const githubContributors = [
    { id: 210107275, login: 'Jackappleteam', contributions: 8 },
    { id: 65928584, login: 'thatkev', contributions: 1 },
];

export const crowdinUsers = [
    { ...people.translator.crowdin, user: people.translator.user as number | null },
    { id: 5002, username: 'hanna', fullName: 'Hanna', user: null },
    { id: 5003, username: 'kenji', fullName: 'Kenji', user: null },
];

// Inserted in language order, so the live app lists them like the Rust app does until its own ordering fix is deployed
export const translators = [
    { crowdinId: 5001, language: 'de', translated: 90, approved: 40, voted: 3 },
    { crowdinId: 5001, language: 'hu', translated: 420, approved: 300, voted: 12 },
    { crowdinId: 5001, language: 'ja', translated: 15, approved: 0, voted: 1 },
    { crowdinId: 5002, language: 'hu', translated: 37, approved: 20, voted: 0 },
    { crowdinId: 5003, language: 'ja', translated: 512, approved: 500, voted: 44 },
    // A hidden credit: still listed on the profile, left out of the sidebar credits
    { crowdinId: 5001, language: 'ar', translated: 12, approved: 4, voted: 0, hide: true },
];

export const translationProgress = [
    { language: 'hu', translation: 100, approval: 97 },
    { language: 'de', translation: 88, approval: 61 },
    { language: 'ja', translation: 74, approval: 70 },
    { language: 'ar', translation: 52, approval: 18 },
];

export const creditOverrides = [
    { crowdinId: 5001, language: 'hu', displayName: 'Toby the Translator', url: 'https://toby.example', createdBy: 3, approvedAt: daysAgo(5) },
];

export const creditProposals = [
    { id: uuid('9000', 1), crowdinId: 5001, language: 'de', displayName: 'Tobias', url: 'https://toby.example/de' as string | null, proposedBy: 3, rejectedAt: null as Date | null },
    { id: uuid('9000', 2), crowdinId: 5001, language: 'ja', displayName: 'トビー', url: null, proposedBy: 3, rejectedAt: daysAgo(2) as Date | null },
];

export const faqEntries = [
    { identifier: 1, topic: 'What is a Discord timestamp?', text: 'A piece of text that Discord shows as a date in the reader’s own time zone.' },
    { identifier: 2, topic: 'Is HammerTime free?', text: 'Yes, both the website and the app are free to use.' },
    { identifier: 3, topic: 'Can I use it on mobile?', text: 'Yes, the website works in mobile browsers.' },
];

export const botCommands = [
    { id: '300000000000000001', name: 'at', description: 'Create a timestamp for a specific time', executions: 15230 as number | null },
    { id: '300000000000000002', name: 'in', description: 'Create a timestamp relative to now', executions: 8120 as number | null },
    { id: '300000000000000003', name: 'ping', description: 'Check whether the app is responding', executions: null as number | null },
];

export const botOptions = [
    { id: uuid('a000', 1), commandId: botCommands[0].id, name: 'hour', description: 'The hour of the day', type: 4, required: true, order: 0, uses: 14100, min: 0 as number | null, max: 23 as number | null },
    { id: uuid('a000', 2), commandId: botCommands[0].id, name: 'format', description: 'The format of the reply', type: 3, required: false, order: 1, uses: 4300, min: null, max: null },
    // The PHP settings page needs both `format` and `columns` to exist on /at
    { id: uuid('a000', 4), commandId: botCommands[0].id, name: 'columns', description: 'Which columns the reply has', type: 3, required: false, order: 2, uses: 900, min: null, max: null },
    { id: uuid('a000', 3), commandId: botCommands[1].id, name: 'minutes', description: 'Minutes from now', type: 4, required: false, order: 0, uses: 6010, min: 0, max: 59 },
];

// Every format gets a name, as the bot registers them: the two apps label a nameless one differently
export const botChoices = Object.entries({
    d: 'Short date',
    f: 'Short date/time',
    t: 'Short time',
    D: 'Long date',
    F: 'Long date/time',
    s: 'Short compact',
    S: 'Long compact',
    R: 'Relative',
    T: 'Long time',
}).map(([value, name], i) => ({ id: uuid('b000', i + 1), optionId: botOptions[1].id, value, name }));
botChoices.push({ id: uuid('b001', 1), optionId: uuid('a000', 4), value: 'preview', name: 'Preview only' });

export const botTranslations = [
    { id: uuid('c000', 1), commandId: botCommands[0].id, locale: 'hu', field: 'name', value: 'ekkor' },
    { id: uuid('c000', 2), commandId: botCommands[0].id, locale: 'hu', field: 'description', value: 'Időbélyeg készítése egy adott időpontra' },
];

export const botTimezones = ['UTC', 'Europe/Budapest', 'America/New_York', 'Asia/Tokyo'];

// The PHP app's morph types; both apps read these rows
const COMMAND_SOURCE_TYPE = 'App\\Models\\BotCommand';
const OPTION_SOURCE_TYPE = 'App\\Models\\BotCommandOption';
const usageSources = [
    ...botCommands.map((c) => ({ sourceType: COMMAND_SOURCE_TYPE, sourceId: c.id })),
    ...botOptions.map((o) => ({ sourceType: OPTION_SOURCE_TYPE, sourceId: o.id })),
];
export const telemetryUsage = usageSources.flatMap((source, s) =>
    Array.from({ length: 120 }, (_, i) => {
        const sources = ['discord-bot'];
        if (i < 60) sources.push('api');
        if (i < 30) sources.push('mcp');

        return sources.map((name, k) => ({
            ...source,
            id: uuid(`d00${s}`, i * 3 + k),
            date: day(i + 1),
            value: 40 + ((i * 37 + s * 11) % 90),
            source: name,
        }));
    }).flat(),
);

export const webhookDeliveries = Array.from({ length: 24 }, (_, i) => ({
    id: uuid('e000', i),
    occurredAt: new Date(Math.floor(NOW.getTime() / 3_600_000 - i - 1) * 3_600_000),
    requests: 40 + ((i * 17) % 60),
    errors: i % 7 === 0 ? 2 : 0,
    avg: 120 + ((i * 13) % 70),
    // Kept equal to the average: the two apps derive the charted p95 differently (see KNOWN_DIFFERENCES.md)
    get p95() {
        return this.avg;
    },
}));

export const pageViews = ['home', 'botInfo', 'legal'].flatMap((route, r) =>
    ['en', 'hu', 'ja'].flatMap((locale, l) =>
        Array.from({ length: 90 }, (_, i) => ({
            id: uuid(`f0${r}${l}`, i),
            route,
            locale,
            amount: 5 + ((i * 7 + r * 19 + l * 5) % 60),
            date: day(i + 1),
            crawler: i % 11 === 0,
        })),
    ),
);
