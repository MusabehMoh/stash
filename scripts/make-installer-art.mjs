/** Draws the installer's pictures from the app's own sprites. Twice the size Windows shows at
 *  100% scaling, with every art pixel an even number wide, so that halving them stays sharp. */
import { writeFileSync } from 'node:fs';
import { PALETTE, rowsOf } from '../src/sprites.ts';

const out = new URL('../src-tauri/installer/', import.meta.url);
const BACKGROUND = '#1f2040'; // The installer's own background, see hooks.nsh.

function canvas(width, height, colour) {
  const pixels = Array.from({ length: height }, () => Array(width).fill(colour));
  const fill = (x, y, w, h, colour) => {
    for (let row = Math.max(0, y); row < Math.min(height, y + h); row++)
      pixels[row].fill(colour, Math.max(0, x), Math.max(0, Math.min(width, x + w)));
  };
  const sprite = (name, scale, x, y) =>
    rowsOf(name).forEach((row, line) =>
      [...row].forEach((letter, column) => {
        if (letter === '.') return;
        const colour = letter === 'c' ? '#ff8577' : PALETTE[letter];
        fill(x + column * scale, y + line * scale, scale, scale, colour);
      }),
    );
  /** A 24-bit Windows bitmap: rows from the bottom up, blue first, padded to 4 bytes. */
  const save = (file) => {
    const stride = Math.ceil((width * 3) / 4) * 4;
    const data = Buffer.alloc(54 + stride * height);
    data.write('BM');
    data.writeUInt32LE(data.length, 2);
    data.writeUInt32LE(54, 10);
    data.writeUInt32LE(40, 14);
    data.writeInt32LE(width, 18);
    data.writeInt32LE(height, 22);
    data.writeUInt16LE(1, 26);
    data.writeUInt16LE(24, 28);
    data.writeUInt32LE(stride * height, 34);
    pixels.forEach((row, y) =>
      row.forEach((colour, x) =>
        data.writeUIntLE(parseInt(colour.slice(1), 16), 54 + (height - 1 - y) * stride + x * 3, 3),
      ),
    );
    writeFileSync(new URL(file, out), data);
  };
  return { fill, sprite, save };
}

/* The picture beside the first and last page: the banner's night scene, upright. */
const P = 4;
const [W, H] = [328, 628];
const GROUND = 143 * P;
const side = canvas(W, H, '#14142b');
const sky = ['#14142b', '#171834', '#1b1c3a', '#1f2040', '#24264c', '#2f2f5e', '#54468a', '#a8648f'];
sky.forEach((colour, i) => side.fill(0, i * 18 * P, W, 18 * P, colour));
[[6, 6], [18, 14], [70, 8], [62, 20], [8, 24], [38, 3], [76, 30], [34, 44], [47, 40], [30, 62], [50, 70]].forEach(([x, y], i) =>
  side.fill(x * P, y * P, P, P, i % 3 ? '#8b96d6' : '#f4f7ff'),
);
const hills = (heights, step, colour) =>
  heights.forEach((h, i) => side.fill(i * step * P, GROUND - h * P, step * P, h * P, colour));
hills([22, 24, 27, 30, 32, 34, 32, 29, 27, 24, 22, 24, 27, 30], 6, '#3a3d78');
hills([8, 11, 14, 17, 19, 17, 14, 11, 9, 8, 9, 12, 15, 18, 20, 18, 15], 5, '#262955');
side.fill(0, GROUND, W, H - GROUND, '#14142b');
side.fill(0, GROUND, W, P, '#2f9c7e');
for (const x of [4, 72, 78]) side.fill(x * P, GROUND - P, P, P, '#2f9c7e');
for (const x of [10, 30, 52, 70]) side.fill(x * P, GROUND + P, 2 * P, P, '#2f9c7e');
side.sprite('image', 2 * P, 29 * P, 8 * P);
side.sprite('link', 2 * P, 4 * P, 33 * P);
side.sprite('code', 2 * P, 54 * P, 32 * P);
side.sprite('text', 2 * P, 3 * P, 60 * P);
side.sprite('color', 2 * P, 55 * P, 60 * P);
[[32, 80, 'b'], [38, 72, 'y'], [44, 77, 'g'], [48, 82, 'r']].forEach(([x, y, c]) => side.fill(x * P, y * P, 2 * P, 2 * P, PALETTE[c]));
side.sprite('chestOpen', 4 * P, 9 * P, GROUND - rowsOf('chestOpen').length * 4 * P);
side.save('sidebar.bmp');

/* The picture in the corner of the other pages. */
const corner = canvas(300, 114, BACKGROUND);
corner.sprite('chestOpen', 6, 190, 18);
corner.sprite('image', 4, 126, 36);
[[112, 24, 's'], [176, 20, 'y'], [100, 78, 's'], [182, 84, 'g']].forEach(([x, y, c]) => corner.fill(x, y, 4, 4, PALETTE[c]));
corner.save('header.bmp');
