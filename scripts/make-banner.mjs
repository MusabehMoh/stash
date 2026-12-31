/** Draws the README's banner, download button and icons from the app's own sprites and fonts. */
import { readFileSync, writeFileSync } from 'node:fs';
import { PALETTE, rowsOf } from '../src/sprites.ts';

const out = new URL('../docs/images/', import.meta.url);
const font = (file) => readFileSync(new URL(`../src/fonts/${file}`, import.meta.url)).toString('base64');

/** One rectangle for each run of equal pixels. */
function draw(rows, scale, x = 0, y = 0, colour = '#ff8577') {
  let rects = '';
  rows.forEach((row, line) => {
    for (const run of row.matchAll(/([^.])\1*/g)) {
      const fill = run[1] === 'c' ? colour : PALETTE[run[1]];
      rects += `<rect x="${x + run.index * scale}" y="${y + line * scale}" width="${run[0].length * scale}" height="${scale}" fill="${fill}"/>`;
    }
  });
  return rects;
}

/* The scene. One art pixel is 14 units; the clips use half of that, as in the app. */
const P = 14;
const [W, H] = [92 * P, 30 * P];
const GROUND = 26 * P;
const chest = { x: 62 * P, y: GROUND - 14 * P };
const mouth = { x: chest.x + 8 * P - 42, y: chest.y - 48 };

const sky = ['#14142b', '#171834', '#1b1c3a', '#1f2040', '#24264c', '#2f2f5e', '#54468a', '#a8648f'];
const bands = sky.map((fill, i) => `<rect y="${i * 3.25 * P}" width="${W}" height="${3.25 * P + 1}" fill="${fill}"/>`);

/** Hills as columns of whole art pixels, from the ground up. */
function hills(heights, step, fill) {
  let d = `M0 ${GROUND}`;
  for (let x = 0, i = 0; x < W; x += step * P, i++) d += `V${GROUND - heights[i % heights.length] * P}H${Math.min(W, x + step * P)}`;
  return `<path d="${d}V${GROUND}Z" fill="${fill}"/>`;
}

const stars = [[4, 3], [14, 2], [22, 2], [31, 3], [47, 2], [53, 8], [58, 3], [88, 4], [84, 1], [9, 9], [50, 12], [89, 11], [44, 10]];
const clips = [
  ['text', 735, 190],
  ['link', 800, 84],
  ['image', 938, 28],
  ['code', 1076, 84],
  ['color', 1141, 190],
];
const sparks = [[-9, -5, 'b'], [-5, -8, 'y'], [5, -8, 'g'], [9, -5, 'r']];
const key = (x, width, label) =>
  `<rect x="${x}" y="296" width="${width}" height="42" fill="#8b96d6"/><rect x="${x}" y="296" width="${width}" height="36" fill="#d5def8"/><text class="mono" x="${x + width / 2}" y="322" font-size="22" text-anchor="middle" fill="#14142b">${label}</text>`;

const banner = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" role="img" aria-label="Stash: clipboard history for Windows. Copied text, links, code, colors and images drop into a pixel-art treasure chest.">
<style>
@font-face{font-family:Pixelify;src:url(data:font/woff2;base64,${font('pixelify-sans-latin-600-normal.woff2')})}
@font-face{font-family:Departure;src:url(data:font/woff2;base64,${font('departure-mono-latin-400-normal.woff2')})}
.name{font:600 168px Pixelify,monospace}.mono{font-family:Departure,monospace}
.bob{animation:bob 3s steps(3) infinite alternate}
.clip{animation:10s cubic-bezier(.5,0,.6,1) infinite}
.gulp{animation:gulp 2s steps(1) infinite}
.spark{opacity:0;animation:2s steps(8) infinite}
.star{animation:blink 5s steps(1) infinite}
@keyframes bob{to{transform:translateY(-14px)}}
@keyframes gulp{58%{transform:none}60%{transform:translateY(7px)}65%{transform:translateY(-7px)}70%{transform:none}}
@keyframes blink{85%{opacity:1}90%{opacity:.25}}
${clips.map(([, x, y], i) => `@keyframes drop${i}{4%{transform:translateY(-14px);opacity:1}8%{transform:translate(${mouth.x - x}px,${mouth.y - y}px)}12%{transform:translate(${mouth.x - x}px,${GROUND - 92 - y}px);opacity:1}12.1%,55%{transform:translate(${mouth.x - x}px,${GROUND - 92 - y}px);opacity:0}55.1%{transform:translateY(-28px);opacity:0}58%,to{transform:none;opacity:1}}`).join('\n')}
${sparks.map(([x, y], i) => `@keyframes spark${i}{0%,60%{transform:none;opacity:0}61%{transform:none;opacity:1}85%{opacity:1}95%,to{transform:translate(${x * P}px,${y * P}px);opacity:0}}`).join('\n')}
@media (prefers-reduced-motion:reduce){*{animation:none!important}}
</style>
<clipPath id="frame"><path d="M${P} 0H${W - P}V${P}H${W}V${H - P}H${W - P}V${H}H${P}V${H - P}H0V${P}H${P}Z"/></clipPath>
<g clip-path="url(#frame)" shape-rendering="crispEdges">
${bands.join('')}
${stars.map(([x, y], i) => `<rect class="star" style="animation-delay:${-((i * 7) % 10) / 2}s" x="${x * P}" y="${y * P}" width="7" height="7" fill="${i % 4 ? '#8b96d6' : '#f4f7ff'}"/>`).join('')}
${hills([4, 5, 6, 7, 8, 9, 8, 7, 6, 5, 4, 5, 6, 5], 3, '#3a3d78')}
${hills([1, 2, 3, 3, 4, 5, 4, 3, 2, 2, 1, 1, 2, 3, 2], 2, '#262955')}
<rect y="${GROUND}" width="${W}" height="${H - GROUND}" fill="#14142b"/>
<rect y="${GROUND}" width="${W}" height="7" fill="#2f9c7e"/>
${[3, 11, 17, 26, 34, 43, 49, 57, 82, 88].map((x) => `<rect x="${x * P}" y="${GROUND - 7}" width="7" height="7" fill="#2f9c7e"/><rect x="${x * P + 14}" y="${GROUND + 7}" width="14" height="7" fill="#2f9c7e"/>`).join('')}
<g class="gulp">${draw(rowsOf('chestOpen'), P, chest.x, chest.y)}</g>
${sparks.map(([, , colour], i) => `<rect class="spark" style="animation-name:spark${i}" x="${chest.x + 7.5 * P}" y="${chest.y + 5 * P}" width="${P}" height="${P}" fill="${PALETTE[colour]}"/>`).join('')}
${clips.map(([name, x, y], i) => `<g class="clip" style="animation-name:drop${i};animation-delay:${i * 2}s"><g class="bob" style="animation-delay:${-i * 0.7}s">${draw(rowsOf(name), 7, x, y)}</g></g>`).join('\n')}
<g class="gulp">${draw(rowsOf('chestOpen').slice(7), P, chest.x, chest.y + 7 * P)}</g>
</g>
<text class="name" x="66" y="190" fill="#14142b">Stash</text>
<text class="name" x="66" y="180" fill="#f4f7ff">Stash</text>
<text class="mono" x="72" y="252" font-size="33" fill="#d5def8">Clipboard history for Windows</text>
${key(72, 80, 'Ctrl')}${key(162, 64, 'Alt')}${key(236, 44, 'V')}<text class="mono" x="298" y="322" font-size="22" fill="#ffd36b">opens it anywhere</text>
</svg>
`;
writeFileSync(new URL('banner.svg', out), banner);

writeFileSync(
  new URL('download.svg', out),
  `<svg xmlns="http://www.w3.org/2000/svg" width="300" height="60" viewBox="0 0 300 60" role="img" aria-label="Download for Windows">
<style>@font-face{font-family:Departure;src:url(data:font/woff2;base64,${font('departure-mono-latin-400-normal.woff2')})}</style>
<g shape-rendering="crispEdges"><path d="M4 0H296V4H300V56H296V60H4V56H0V4H4Z" fill="#14142b"/><path d="M4 4H296V56H4Z" fill="#d98b3a"/><path d="M4 4H296V50H4Z" fill="#ffd36b"/></g>
<text x="150" y="35" font-family="Departure,monospace" font-size="22" text-anchor="middle" fill="#14142b">Download for Windows</text>
</svg>
`,
);

for (const [name, colour] of [['text'], ['link'], ['code'], ['image'], ['color', '#ff8577'], ['pin', '#ff8577']]) {
  const rows = rowsOf(name);
  writeFileSync(
    new URL(`icon-${name}.svg`, out),
    `<svg xmlns="http://www.w3.org/2000/svg" width="${rows[0].length * 3}" height="${rows.length * 3}" viewBox="0 0 ${rows[0].length} ${rows.length}" shape-rendering="crispEdges">${draw(rows, 1, 0, 0, colour)}</svg>\n`,
  );
}
