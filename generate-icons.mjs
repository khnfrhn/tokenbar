import sharp from 'sharp';
import pngToIco from 'png-to-ico';
import { readFileSync, writeFileSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const iconsDir = join(__dirname, 'src-tauri', 'icons');
const svgPath = join(iconsDir, 'icon-source.svg');

const svgBuffer = readFileSync(svgPath);

const sizes = [
  { name: '32x32.png', size: 32 },
  { name: '128x128.png', size: 128 },
  { name: '128x128@2x.png', size: 256 },
  { name: 'icon.png', size: 512 },
  { name: 'Square30x30Logo.png', size: 30 },
  { name: 'Square44x44Logo.png', size: 44 },
  { name: 'Square71x71Logo.png', size: 71 },
  { name: 'Square89x89Logo.png', size: 89 },
  { name: 'Square107x107Logo.png', size: 107 },
  { name: 'Square142x142Logo.png', size: 142 },
  { name: 'Square150x150Logo.png', size: 150 },
  { name: 'Square284x284Logo.png', size: 284 },
  { name: 'Square310x310Logo.png', size: 310 },
  { name: 'StoreLogo.png', size: 50 },
];

async function generateIcons() {
  for (const { name, size } of sizes) {
    await sharp(svgBuffer, { density: 300 })
      .resize(size, size)
      .png()
      .toFile(join(iconsDir, name));
    console.log(`✓ Generated ${name}`);
  }
  
  // Generate ICO from 256x256 PNG
  const png256Path = join(iconsDir, 'icon-256.png');
  await sharp(svgBuffer, { density: 300 })
    .resize(256, 256)
    .png()
    .toFile(png256Path);
  
  const icoBuffer = await pngToIco(png256Path);
  writeFileSync(join(iconsDir, 'icon.ico'), icoBuffer);
  console.log('✓ Generated icon.ico');
  
  console.log('\nDone! All icons generated.');
}

generateIcons().catch(console.error);
