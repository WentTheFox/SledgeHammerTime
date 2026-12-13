import { promises as fs } from 'fs';
import path from 'path';
import sharp from 'sharp';

/**
 * Generates the social preview images (public/logos/social*.png) from the source assets in
 * resources/img/social: the gradient background, the HammerTime lockup (hammer + wordmark, transparent),
 * and a clean capture of each public page (navigation, notices and page background hidden).
 *
 * Without arguments it only composites from the committed captures. With --capture it first re-takes the
 * page captures from SOCIAL_IMAGE_BASE_URL (default https://hammertime.lc, the local dev site) with
 * Playwright, replacing the assets below, then composites. The picker (home) capture is its card element;
 * the other pages capture their <main> element (the add-bot page has none, so its centered content is clipped).
 */
const rootDir = path.join(import.meta.dirname, '..');
const assetsDir = path.join(rootDir, 'resources/img/social');
const width = 1200;
const height = 630;

interface SocialPage {
  id: string;
  /** Path of the page to capture, on the capture base URL */
  path: string;
  /** Capture asset, relative to resources/img/social */
  asset: string;
  /** Generated image, relative to public/logos */
  output: string;
}

const pages: SocialPage[] = [
  { id: 'picker', path: '/en', asset: 'picker.png', output: 'social.png' },
  { id: 'api', path: '/en/api', asset: 'pages/api.png', output: 'social-api.png' },
  { id: 'app', path: '/en/app', asset: 'pages/app.png', output: 'social-app.png' },
  { id: 'legal', path: '/en/legal', asset: 'pages/legal.png', output: 'social-legal.png' },
  { id: 'design', path: '/en/design', asset: 'pages/design.png', output: 'social-design.png' },
  { id: 'add-bot', path: '/en/add-bot', asset: 'pages/add-bot.png', output: 'social-add-bot.png' },
];

/** How much of the top of a 1080px-wide capture the composite shows (the rest is below the fold) */
const CAPTURE_TOP_HEIGHT = 417;
const DISPLAY_WIDTH = 880;
const DISPLAY_HEIGHT = 340;

/**
 * Hides the site navigation, notice banners and fixed bottom bars in the page, and clears the page
 * background behind the capture target, the same way the picker capture was originally taken.
 */
const hideChrome = `
  const hide = (el) => {
    if (el && getComputedStyle(el).display !== 'none') el.style.display = 'none';
  };
  hide(document.querySelector('.header'));
  hide(document.querySelector('aside.sidebar'));
  document.querySelectorAll('.alert').forEach(hide);
  for (const node of document.querySelectorAll('body *')) {
    const cs = getComputedStyle(node);
    const r = node.getBoundingClientRect();
    if (cs.position === 'fixed' && Math.abs(r.bottom - innerHeight) < 2 && r.height > 10 && r.height < 80 && r.width > innerWidth / 2) {
      hide(node);
    }
  }
  let ancestor = document.querySelector('main')?.parentElement;
  while (ancestor) {
    ancestor.style.backgroundImage = 'none';
    ancestor.style.backgroundColor = 'transparent';
    ancestor = ancestor.parentElement;
  }
  document.documentElement.style.backgroundImage = 'none';
  document.documentElement.style.backgroundColor = 'transparent';
  document.body.style.backgroundImage = 'none';
  document.body.style.backgroundColor = 'transparent';
`;

const capturePages = async () => {
  const baseUrl = (process.env.SOCIAL_IMAGE_BASE_URL ?? 'https://hammertime.lc').replace(/\/+$/, '');
  // Loaded lazily: compositing alone must not need a browser installed
  const { chromium } = await import('playwright');
  const browser = await chromium.launch();
  const context = await browser.newContext({
    viewport: { width: 1920, height: 1080 },
    // Captured at twice the size of the stored assets, so downscaling them stays crisp
    deviceScaleFactor: 2,
    colorScheme: 'dark',
    ignoreHTTPSErrors: true,
    userAgent: 'Mozilla/5.0 (compatible; ScreenshotsWorkflow; +https://github.com/WentTheFox/SledgeHammerTime)',
  });

  for (const pageDef of pages) {
    const page = await context.newPage();
    try {
      await page.goto(`${baseUrl}${pageDef.path}`, { waitUntil: 'load', timeout: 60_000 });
      await page.waitForTimeout(2500);

      const target = pageDef.id === 'picker'
        ? page.locator('.card:has-text("Chat syntax")').first()
        : page.locator('main').first();
      const hasMain = pageDef.id !== 'picker' && (await target.count()) > 0;

      await page.evaluate(hideChrome);
      await page.waitForTimeout(800);

      const targetDir = path.join(assetsDir, path.dirname(pageDef.asset));
      await fs.mkdir(targetDir, { recursive: true });
      const assetPath = path.join(assetsDir, pageDef.asset);
      let captured: Buffer;
      if (pageDef.id === 'picker' || hasMain) {
        captured = await target.screenshot({ omitBackground: true });
      } else {
        // No <main> on this page (add-bot is a minimal centered page): clip to its content cluster,
        // with the ancestors' backgrounds cleared like hideChrome does for <main> pages
        const clip = await page.evaluate(() => {
          const pageEl = document.querySelector('.page');
          let ancestor: HTMLElement | null = pageEl;
          while (ancestor) {
            ancestor.style.backgroundImage = 'none';
            ancestor.style.backgroundColor = 'transparent';
            ancestor = ancestor.parentElement;
          }
          document.documentElement.style.backgroundImage = 'none';
          document.documentElement.style.backgroundColor = 'transparent';
          document.body.style.backgroundImage = 'none';
          document.body.style.backgroundColor = 'transparent';
          if (!pageEl) return null;
          const rects = [...pageEl.children].map((child) => child.getBoundingClientRect());
          const pad = 24;
          return {
            x: Math.max(0, Math.min(...rects.map((r) => r.x)) - pad),
            y: Math.max(0, Math.min(...rects.map((r) => r.y)) - pad),
            width: Math.max(...rects.map((r) => r.x + r.width)) - Math.min(...rects.map((r) => r.x)) + pad * 2,
            height: Math.max(...rects.map((r) => r.y + r.height)) - Math.min(...rects.map((r) => r.y)) + pad * 2,
          };
        });
        captured = await page.screenshot({ clip: clip ?? undefined, omitBackground: true });
      }
      // Normalise to the width the composite expects. Element captures of whole pages can be very tall,
      // so (except for the clipped add-bot content, which is short) only the top band that the composite
      // shows is kept, which also keeps the committed assets small.
      const resized = await sharp(captured).resize(1080).png().toBuffer();
      const resizedMeta = await sharp(resized).metadata();
      const stored = pageDef.id === 'add-bot' || !resizedMeta.height || resizedMeta.height <= CAPTURE_TOP_HEIGHT
        ? resized
        : await sharp(resized).extract({ left: 0, top: 0, width: resizedMeta.width ?? 1080, height: CAPTURE_TOP_HEIGHT }).png().toBuffer();
      await fs.writeFile(assetPath, stored);
      await fs.stat(assetPath);
    } finally {
      await page.close();
    }
  }

  await context.close();
  await browser.close();
};

const compositePage = async (pageDef: SocialPage, lockup: Buffer, lockupHeight: number) => {
  const assetPath = path.join(assetsDir, pageDef.asset);
  // Fit the capture inside the display box without distorting it (the add-bot capture is taller than the
  // box once its content is shown whole), then center it horizontally on the shared baseline
  const picker = await sharp(assetPath)
    .resize(DISPLAY_WIDTH, DISPLAY_HEIGHT, { fit: 'inside' })
    .png()
    .toBuffer();
  const pickerMeta = await sharp(picker).metadata();

  await sharp(path.join(assetsDir, 'background.png'))
    .composite([
      {
        input: lockup,
        left: Math.round((width - 760) / 2),
        top: 110 - Math.round(lockupHeight / 2),
      },
      {
        input: picker,
        left: Math.round((width - (pickerMeta.width ?? DISPLAY_WIDTH)) / 2),
        top: height - 24 - (pickerMeta.height ?? DISPLAY_HEIGHT),
      },
    ])
    .png({ compressionLevel: 9 })
    .toFile(path.join(rootDir, 'public/logos', pageDef.output));
};

void (async () => {
  if (process.argv.includes('--capture')) {
    await capturePages();
  }

  const lockup = await sharp(path.join(assetsDir, 'lockup.png')).resize(760).png().toBuffer();
  const lockupMeta = await sharp(lockup).metadata();
  for (const pageDef of pages) {
    await compositePage(pageDef, lockup, lockupMeta.height ?? 154);
  }
})();
