import { defineConfig } from '@playwright/test';

// Fixed once, before the workers fork: the fixture's dates and the browsers' clocks are all relative to it
// On the minute, so the few seconds the clock is moved forward to finish a chart's animation never change what it says
process.env.PARITY_NOW ||= new Date(Math.floor(Date.now() / 60_000) * 60_000).toISOString();

export default defineConfig({
    testDir: './specs',
    outputDir: './.output/results',
    snapshotPathTemplate: './.output/reference/{testFileName}/{arg}{ext}',
    globalSetup: './stack/global-setup.ts',
    fullyParallel: true,
    workers: Number(process.env.PARITY_WORKERS || 2),
    // A retry would let a flaky difference through
    retries: 0,
    forbidOnly: !!process.env.CI,
    timeout: 120_000,
    updateSnapshots: 'none',
    expect: { timeout: 10_000 },
    reporter: process.env.CI
        ? [['list'], ['blob', { outputDir: './.output/blob' }]]
        : [['list'], ['html', { outputFolder: './.output/report', open: 'never' }]],
});
