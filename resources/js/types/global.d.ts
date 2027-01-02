import { PageProps as AppPageProps } from './';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: AppPageProps;
    }
}

export {};

declare const __GIT_COMMIT_HASH__: string | null;
declare const __GIT_COMMIT_DATE__: string | null;
