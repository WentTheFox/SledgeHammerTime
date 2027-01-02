import type { FullConfig } from '@playwright/test';
import { instance, kinds, SIDES } from './env';
import { downAll, prepareImages, upInstance, upShared } from './stack';

export default async function globalSetup(config: FullConfig) {
    const images = await prepareImages(new Set(Object.values(kinds())));
    const teardown = async () => {
        if (!process.env.PARITY_KEEP) await downAll();
    };

    await downAll();
    try {
        await upShared();
        const workers = Array.from({ length: config.workers }, (_, i) => i);
        await Promise.all(workers.flatMap((worker) => SIDES.map((side) => upInstance(instance(worker, side), images))));
    } catch (error) {
        await teardown();
        throw error;
    }

    return teardown;
}
