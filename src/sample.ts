/** Development only: sample clips for looking at the window in a browser. Not part of the build. */
import type { Api, Detail, StashEvent, Status } from './api';
import type { Clip, Kind } from './picker';

const MIN = 60_000;
const params = new URLSearchParams(location.search);
const picture = () => {
  const canvas = document.createElement('canvas');
  canvas.width = 640;
  canvas.height = 360;
  const g = canvas.getContext('2d')!;
  const sky = g.createLinearGradient(0, 0, 0, 360);
  sky.addColorStop(0, '#4a62c8');
  sky.addColorStop(1, '#ff8577');
  g.fillStyle = sky;
  g.fillRect(0, 0, 640, 360);
  g.fillStyle = '#2b2e5a';
  for (let x = 0; x < 640; x += 40) g.fillRect(x, 260 - ((x * 7) % 90), 40, 200);
  return canvas.toDataURL();
};

const rows: [Kind, string, number, boolean?][] = [
  ['text', 'Ship the invoice draft before Friday. Ask Dana to double-check the totals on page 2, then send it to the client with the updated terms.', 0, true],
  ['link', 'https://docs.rs/tauri/latest/tauri/', 2, true],
  ['code', 'npm run build && npm test', 8],
  ['color', '#FF8577', 14],
  ['image', 'Image 640 × 360', 31],
  ['text', 'hello@example.com', 64],
  ['code', 'SELECT id, name\nFROM clips\nWHERE pinned = 1\nORDER BY used_at DESC;', 70],
  ['link', 'https://github.com/rust-lang/rust/releases', 130],
  ['text', 'Meeting moved to 3:30 in the small room', 200],
  ['color', 'hsl(160 66% 67%)', 1500],
];
if (params.has('images')) for (let i = 0; i < 30; i++) rows.push(['image', `Image 640 × ${360 + i}`, 40 + i]);
const many = Number(params.get('many') ?? 14);
for (let i = 1; i <= many; i++) rows.push(['text', `Older note number ${i}`, 1500 + i * 700]);

let all: (Clip & { removed?: boolean })[] = params.has('empty')
  ? []
  : rows.map(([kind, preview, minutes, pinned], i) => ({
      id: rows.length - i,
      kind,
      preview,
      pinned: !!pinned,
      usedAt: Date.now() - minutes * MIN,
    }));
let status: Status = { paused: params.has('paused'), hotkeyOk: !params.has('nohotkey'), saveFailed: false, historyDamaged: false };
const listeners = new Map<StashEvent, (wasHidden?: boolean) => void>();
const fire = (event: StashEvent, wasHidden?: boolean) => listeners.get(event)?.(wasHidden);
const find = (id: number) => all.find((clip) => clip.id === id);

export const sample: Api = {
  list: async (query) =>
    all
      .filter((c) => !c.removed && c.preview.toLowerCase().includes(query.toLowerCase()))
      .sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.usedAt - a.usedAt)
      .map((c) => ({ ...c })),
  detail: async (id): Promise<Detail | null> => {
    const clip = find(id);
    if (!clip) return null;
    if (clip.kind === 'image') return { type: 'image', url: picture(), width: 640, height: 360 };
    return { type: 'text', text: clip.preview, totalChars: clip.preview.length };
  },
  paste: async () => console.log('paste'),
  setPinned: async (id, pinned) => void (find(id)!.pinned = pinned),
  remove: async (id) => void (find(id)!.removed = true),
  restore: async (id) => void (find(id)!.removed = false),
  forgetRemoved: async () => void (all = all.filter((c) => !c.removed)),
  clearHistory: async () => {
    const before = all.length;
    all = all.filter((c) => c.pinned);
    fire('clips-changed');
    return before - all.length;
  },
  status: async () => status,
  setPaused: async (paused) => {
    status = { ...status, paused };
    fire('status-changed');
  },
  hide: async () => void setTimeout(() => fire('opened'), 700),
  startDrag: async () => console.log('move'),
  startResize: async (edge) => console.log('resize', edge),
  ready: async () => fire('opened'),
  on: async (event, run) => void listeners.set(event, run),
};

Object.assign(window, {
  stash: {
    api: sample,
    fire,
    copy: (preview: string) => {
      all.push({ id: Date.now(), kind: 'text', preview, pinned: false, usedAt: Date.now() });
      fire('clips-changed');
    },
  },
});
