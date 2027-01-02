import { requestJson } from '@/utils/http';
import { Config as ZiggyConfig } from 'ziggy-js';
import { PageProps as AppPageProps } from './';

declare global {
  interface Window {
    requestJson: typeof requestJson;
  }

  const Ziggy: ZiggyConfig;
}

declare module '@inertiajs/core' {
  export interface InertiaConfig {
    sharedPageProps: AppPageProps;
  }
}

export {};
