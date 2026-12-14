// Visits every URL from a JSON file ({ "<key>": ["https://..."] }) and saves a screenshot per page.
// Configured through environment variables, see .github/workflows/screenshots.yml
const { chromium } = require('playwright');
const fs = require('node:fs');
const path = require('node:path');

const toFileName = (url) => {
  const { hostname, pathname } = new URL(url);
  // Keep multiple pages of the same domain apart by appending the path
  const simplifiedHostname = hostname.replace(/[^a-z0-9]+/gi, '');
  const simplifiedPath = pathname.replace(/^\/+|\/+$/g, '').replace(/[^a-z0-9]+/gi, '-').replace(/-+$/, '');
  return `${simplifiedHostname}${simplifiedPath ? `-${simplifiedPath}` : ''}.png`;
};

(async () => {
  const outputDir = process.env.OUTPUT_DIR;
  const urls = [
    'https://old.hammertime.cyou/',
    'https://rebane2001.com/discord-colored-text-generator/',
    'https://sesh.fyi/timestamp/',
    'https://discord-timestamps.com/',
    'https://r.3v.fi/discord-timestamps/',
    'https://web.archive.org/web/https://discordtimestamp.com/',
    'https://timestamp.tools/tools/discord-timestamp',
    'https://www.discordutils.com/timestamps',
    'https://discordtimestampgenerator.com/',
    'https://discord-timestamp.org/',
    'https://timestamp.dabric.xyz/',
    'https://message.style/app/tools/timestamps',
  ];
  const viewport = { width: 1920, height: 1080 };

  const browser = await chromium.launch();
  let failures = 0;

  // One subfolder per color scheme, sites that support prefers-color-scheme render differently in each.
  // Both schemes are captured in a single page load: emulateMedia flips prefers-color-scheme live, which
  // halves the loads (and the chances of a slow site timing out on one of the two passes).
  for (const colorScheme of ['light', 'dark']) {
    fs.mkdirSync(path.join(outputDir, colorScheme), { recursive: true });
  }
  const context = await browser.newContext({ viewport, userAgent: process.env.USER_AGENT });

  for (const url of urls) {
    const page = await context.newPage();
    // web.archive.org is slow and keeps making requests long after the page has loaded, so networkidle may
    // never settle there: wait for load instead, with a generous timeout
    const isWebArchive = url.startsWith('https://web.archive.org/');
    let loadFailed = false;
    try {
      await page.goto(url, { waitUntil: isWebArchive ? 'load' : 'networkidle', timeout: isWebArchive ? 120_000 : 30_000 });
    } catch (e) {
      loadFailed = true;
      failures++;
      console.error(`✘ ${url}: ${e.message}`);
    }

    if (!loadFailed) {
      for (const colorScheme of ['light', 'dark']) {
        try {
          await page.emulateMedia({ colorScheme });
          // Let the switched theme's styles and transitions settle before capturing
          await page.waitForTimeout(500);
          const file = path.join(outputDir, colorScheme, toFileName(url));
          await page.screenshot({
            path: file,
            fullPage: false,
            style:
              // Hide Web Archive header and its donation banner. Its archived pages also fill their side
              // rails with house ads that render as white boxes in these captures (the ad slots in the
              // asides), so fade the asides out on archive.org pages: opacity keeps the grid layout the
              // main column sits in, display:none would collapse it.
              '#wm-ipp-base{display:none!important}#donato{display:none!important}' + (isWebArchive ? 'aside{opacity:0!important}' : '')
          });
          console.log(`✔ [${colorScheme}] ${url} -> ${file}`);
        } catch (e) {
          failures++;
          console.error(`✘ [${colorScheme}] ${url}: ${e.message}`);
        }
      }
    }

    await page.close();
  }

  await context.close();

  await browser.close();
  if (failures) process.exit(1);
})();
