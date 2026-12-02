import { PageProps as AppPageProps } from './';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: AppPageProps;
    }
}

export {};
