// Gathers the built installers into build/downloads/ and lists them in resources/downloads.json, which /downloads shows.
//   saola build main:macos --release, saola build main:android --release
//   gh run download <run of "Desktop installers"> -D build/installers
//   npm run downloads
//   gh release create v<version> build/downloads/*        then deploy the site
import { createHash } from 'node:crypto';
import { copyFileSync, globSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { basename } from 'node:path';

const { version } = JSON.parse(readFileSync('platforms/tauri/src-tauri/tauri.conf.json', 'utf8'));
const out = 'build/downloads';
// system, text of the button, built file, name to publish (default: as built)
const sources = [
    ['macos', 'Apple silicon, Intel (.dmg)', 'build/macos/Saola.dmg', `Saola_${version}_macos.dmg`],
    ['windows', 'Setup (.exe)', `build/installers/**/*_${version}_*.exe`],
    ['windows', 'MSI (.msi)', `build/installers/**/*_${version}_*.msi`],
    ['linux', 'AppImage', `build/installers/**/*_${version}_*.AppImage`],
    ['linux', 'Debian, Ubuntu (.deb)', `build/installers/**/*_${version}_*.deb`],
    ['linux', 'Fedora (.rpm)', `build/installers/**/*-${version}-*.rpm`],
    ['android', 'APK (.apk)', 'build/android/Saola.apk', `Saola_${version}_android.apk`],
];

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const files = [];
for (const [os, label, pattern, publishAs] of sources) {
    const [path] = globSync(pattern);
    if (!path) {
        console.warn(`- ${os}: no ${pattern}`);
        continue;
    }
    const data = readFileSync(path);
    // Android installs only signed packages, and an app signed with a debug key can never be updated from a release.
    if (os === 'android' && (!data.includes('APK Sig Block 42') || data.includes('Android Debug'))) {
        console.warn(`- android: ${path} has no release signature, see platforms/android/keystore.properties.example`);
        continue;
    }
    const name = publishAs ?? basename(path);
    copyFileSync(path, `${out}/${name}`);
    files.push({ os, label, name, size: data.length, sha256: createHash('sha256').update(data).digest('hex') });
    console.log(`✓ ${name}`);
}
const date = new Date().toLocaleDateString('sv');
writeFileSync('resources/downloads.json', `${JSON.stringify({ version, date, files }, null, 4)}\n`);
