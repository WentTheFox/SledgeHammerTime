import { promises as fs } from 'fs';
import path from 'path';
import sharp from 'sharp';

/**
 * Composites public/logos/social.png (the Open Graph / link-preview image) from the source assets in
 * resources/img/social: the gradient background, the HammerTime lockup (hammer + wordmark, transparent),
 * and a capture of the timestamp picker (page background and navigation hidden, corners transparent).
 * To refresh the picker capture, re-take it from the running site and replace picker.png first.
 */
const rootDir = path.join(import.meta.dirname, '..');
const assetsDir = path.join(rootDir, 'resources/img/social');

void (async () => {
  const width = 1200;
  const height = 630;

  const lockup = await sharp(path.join(assetsDir, 'lockup.png')).resize(760).png().toBuffer();
  const lockupMeta = await sharp(lockup).metadata();

  const pickerMeta = await sharp(path.join(assetsDir, 'picker.png')).metadata();
  const pickerWidth = 880;
  const pickerHeight = 340;
  const picker = await sharp(path.join(assetsDir, 'picker.png'))
    .extract({ left: 0, top: 0, width: pickerMeta.width ?? 1080, height: 417 })
    .resize(pickerWidth, pickerHeight)
    .png()
    .toBuffer();

  await sharp(path.join(assetsDir, 'background.png'))
    .composite([
      {
        input: lockup,
        left: Math.round((width - (lockupMeta.width ?? 760)) / 2),
        top: 110 - Math.round((lockupMeta.height ?? 154) / 2),
      },
      {
        input: picker,
        left: Math.round((width - pickerWidth) / 2),
        top: height - 24 - pickerHeight,
      },
    ])
    .png({ compressionLevel: 9 })
    .toFile(path.join(rootDir, 'public/logos/social.png'));

  await fs.stat(path.join(rootDir, 'public/logos/social.png'));
})();
