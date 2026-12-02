export interface User {
    id: number;
    name: string;
}

export type PageProps<T extends Record<string, unknown> = Record<string, unknown>> = T & {
    name?: string;
    /** The locale the server resolved, e.g. `en` or `pt_BR` */
    locale?: string;
    auth?: {
        user: User | null;
    };
};
