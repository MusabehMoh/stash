/** Draws CopyLoot and moves things on screen. Decides nothing. */
import type { Detail, Status } from './api';
import { ago, count } from './format';
import type { Clip, Kind } from './picker';
import { PALETTE, rowsOf, type SpriteName } from './sprites';

const ROW = 46;
const KIND_NAMES: Record<Kind, string> = {
  text: 'Text',
  link: 'Link',
  code: 'Code',
  color: 'Color',
  image: 'Image',
};

const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;

export const ui = {
  window: $('window'),
  head: $('head'),
  edges: $('edges'),
  close: $<HTMLButtonElement>('close'),
  search: $<HTMLInputElement>('search'),
  list: $('list'),
  content: $('content'),
  paste: $<HTMLButtonElement>('paste'),
  pin: $<HTMLButtonElement>('pin'),
  remove: $<HTMLButtonElement>('remove'),
  undo: $<HTMLButtonElement>('undo'),
  resume: $<HTMLButtonElement>('resume'),
  clearSearch: $<HTMLButtonElement>('clear-search'),
  clearDialog: $<HTMLDialogElement>('clear-dialog'),
  clearCancel: $<HTMLButtonElement>('clear-cancel'),
  clearConfirm: $<HTMLButtonElement>('clear-confirm'),
};

/* Sprites */

const drawn = new Map<string, string>();

function sprite(name: SpriteName, scale: number, colour = ''): HTMLImageElement {
  const rows = rowsOf(name);
  const width = rows[0]!.length;
  const key = name + colour;
  let url = drawn.get(key);
  if (!url) {
    const canvas = document.createElement('canvas');
    canvas.width = width;
    canvas.height = rows.length;
    const pen = canvas.getContext('2d')!;
    rows.forEach((row, y) =>
      [...row].forEach((letter, x) => {
        const fill = letter === 'c' ? colour : PALETTE[letter];
        if (!fill) return;
        pen.fillStyle = fill;
        pen.fillRect(x, y, 1, 1);
      }),
    );
    url = canvas.toDataURL();
    // Any colour can be copied, so do not keep every one of them for ever.
    if (drawn.size > 200) drawn.clear();
    drawn.set(key, url);
  }
  const image = new Image(width * scale, rows.length * scale);
  image.alt = '';
  image.src = url;
  return image;
}

const kindSprite = (clip: Clip, scale: number) =>
  sprite(clip.kind, scale, clip.kind === 'color' ? clip.preview : '');

export function drawFixedArt(): void {
  for (const slot of document.querySelectorAll<HTMLElement>('[data-sprite]')) {
    slot.replaceChildren(sprite(slot.dataset.sprite as SpriteName, 2, slot.dataset.colour));
  }
  const chest = $('chest');
  const shut = sprite('chest', 4);
  shut.className = 'lid-shut';
  const open = sprite('chestOpen', 4);
  open.className = 'lid-open';
  chest.append(shut, open);
  const sparks: [number, number, string][] = [
    [-26, -14, 'b'],
    [-12, -20, 'y'],
    [12, -20, 'g'],
    [26, -14, 'r'],
  ];
  for (const [x, y, colour] of sparks) {
    const spark = document.createElement('i');
    spark.className = 'spark';
    spark.style.setProperty('--x', `${x}px`);
    spark.style.setProperty('--y', `${y}px`);
    spark.style.background = PALETTE[colour]!;
    chest.append(spark);
  }
}

/** Departure Mono is drawn on an 11-pixel grid; whole and half steps of it look clean. */
export function fitTextToPixels(): void {
  const ratio = window.devicePixelRatio;
  const size = (Math.max(2, Math.round((16 * ratio) / 5.5)) * 5.5) / ratio;
  document.documentElement.style.setProperty('--text', `${size}px`);
}

/** Restarts a CSS animation by putting its class back, and takes it off when done. */
function play(element: HTMLElement, name: string, ms: number): Promise<void> {
  element.classList.remove(name);
  void element.offsetWidth;
  element.classList.add(name);
  return new Promise((done) =>
    setTimeout(() => {
      element.classList.remove(name);
      done();
    }, ms),
  );
}

export const calm = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

/* Window */

let openings = 0;

export function playOpen(): void {
  const opening = ++openings;
  ui.window.classList.remove('closed', 'closing', 'opening');
  void ui.window.offsetWidth;
  ui.window.classList.add('opening');
  setTimeout(() => {
    if (opening === openings) ui.window.classList.remove('opening');
  }, 700);
}

export async function playClose(): Promise<void> {
  const closing = ++openings;
  ui.window.classList.remove('opening');
  if (!calm()) await play(ui.window, 'closing', 90);
  if (closing === openings) ui.window.classList.add('closed'); // Unless it opened again.
}

export const undoClose = () => ui.window.classList.remove('closed');

export const chestGulps = () => void play($('chest'), 'gulp', 560);

/** The chosen clip and the Paste button light up while the window closes. */
export const flashPaste = () => void play(ui.window, 'pasting', 200);

/* List */

const rows = $('rows');
const cursor = $('cursor');
const shownRows = new Map<number, HTMLElement>();
let clips: Clip[] = [];
let selected = -1;

export const pageSize = () => Math.floor(ui.list.clientHeight / ROW) - 1;

/**
 * Shows the clips. With `glide`, rows that are already on screen move to their new
 * places and rows that are gone drop out; without it the list is simply replaced.
 */
export function showClips(next: Clip[], index: number, glide: boolean): void {
  const gliding = glide && !calm();
  const kept = new Set(next.map((clip) => clip.id));
  for (const [id, row] of shownRows) {
    if (gliding && kept.has(id)) continue;
    shownRows.delete(id);
    if (gliding) dropOut(row);
    else row.remove();
  }
  const before = new Set(shownRows.keys());
  clips = next;
  rows.style.height = `${next.length * ROW}px`;
  $('count').textContent = count(next.length, 'clip');
  select(index, gliding);
  if (gliding) {
    for (const [id, row] of shownRows) if (!before.has(id)) dropIn(row);
  }
}

/** Moves the highlight. `glide` is off while a key is held, so it never lags behind. */
export function select(index: number, glide: boolean): void {
  selected = index;
  rows.classList.toggle('glide', glide);
  cursor.hidden = index < 0;
  if (index >= 0) cursor.style.transform = `translateY(${index * ROW}px)`;
  scrollToSelected();
  drawRows();
  const id = clips[index]?.id;
  if (id === undefined) ui.search.removeAttribute('aria-activedescendant');
  else ui.search.setAttribute('aria-activedescendant', `clip-${id}`);
}

function scrollToSelected(): void {
  if (selected < 0) return;
  const top = selected * ROW;
  const { scrollTop, clientHeight } = ui.list;
  if (top < scrollTop) ui.list.scrollTop = top;
  else if (top + ROW > scrollTop + clientHeight) ui.list.scrollTop = top + ROW - clientHeight;
}

/** Only rows in sight are in the page, so 1,000 clips scroll as smoothly as 10. */
function drawRows(): void {
  const first = Math.max(0, Math.floor(ui.list.scrollTop / ROW) - 2);
  const last = Math.min(clips.length, first + Math.ceil(ui.list.clientHeight / ROW) + 5);
  const now = Date.now();
  const wanted = new Set<number>();
  for (let i = first; i < last; i++) {
    const clip = clips[i]!;
    wanted.add(clip.id);
    let row = shownRows.get(clip.id);
    if (!row) {
      row = makeRow(clip);
      shownRows.set(clip.id, row);
      rows.append(row);
    }
    row.style.transform = `translateY(${i * ROW}px)`;
    row.style.setProperty('--i', String(i - first));
    row.setAttribute('aria-selected', String(i === selected));
    row.setAttribute('aria-posinset', String(i + 1));
    row.setAttribute('aria-setsize', String(clips.length));
    row.querySelector('.row-time')!.textContent = ago(clip.usedAt, now);
    showPin(row, clip.pinned);
  }
  for (const [id, row] of shownRows) {
    if (wanted.has(id)) continue;
    row.remove();
    shownRows.delete(id);
  }
}

ui.list.addEventListener('scroll', drawRows, { passive: true });
new ResizeObserver(() => {
  scrollToSelected();
  drawRows();
}).observe(ui.list);

function makeRow(clip: Clip): HTMLElement {
  const row = document.createElement('div');
  row.className = 'row';
  row.id = `clip-${clip.id}`;
  row.dataset.id = String(clip.id);
  row.setAttribute('role', 'option');
  const icon = document.createElement('span');
  icon.className = 'icon';
  icon.append(kindSprite(clip, 2));
  const text = document.createElement('span');
  text.className = 'row-text';
  text.textContent = clip.preview.replace(/\s+/g, ' ');
  const time = document.createElement('span');
  time.className = 'row-time';
  row.append(icon, text, time);
  return row;
}

function showPin(row: HTMLElement, pinned: boolean): void {
  const pin = row.querySelector('.row-pin');
  if (pinned && !pin) {
    const mark = document.createElement('span');
    mark.className = 'icon row-pin';
    const image = sprite('pin', 2, PALETTE.r);
    image.alt = 'Pinned';
    mark.append(image);
    row.querySelector('.row-time')!.before(mark);
    if (rows.classList.contains('glide')) {
      mark.animate([{ transform: 'translateY(-10px)', opacity: 0 }, { transform: 'none', opacity: 1 }], {
        duration: 160,
        easing: 'steps(5)',
      });
    }
  } else if (!pinned) pin?.remove();
}

const place = (row: HTMLElement) => row.style.transform;

function dropIn(row: HTMLElement): void {
  row.animate(
    [
      { transform: `${place(row)} translateY(-22px)`, opacity: 0 },
      { transform: place(row), opacity: 1 },
    ],
    { duration: 200, easing: 'cubic-bezier(.2,1.4,.4,1)' },
  );
}

function dropOut(row: HTMLElement): void {
  row.removeAttribute('id');
  row.setAttribute('aria-hidden', 'true');
  row.style.pointerEvents = 'none';
  row.animate(
    [
      { transform: place(row), opacity: 1 },
      { transform: `${place(row)} translateX(36px)`, opacity: 0 },
    ],
    { duration: 120, easing: 'steps(5)', fill: 'forwards' },
  ).onfinish = () => row.remove();
}

/* Card */

export function showCard(clip: Clip, swap: boolean): void {
  $('card-icon').replaceChildren(kindSprite(clip, 4));
  $('card-kind').textContent = KIND_NAMES[clip.kind];
  const pinLabel = clip.pinned ? 'Unpin' : 'Pin';
  $('pin-label').textContent = pinLabel;
  $('pin-hint').textContent = pinLabel;
  showAge(clip);
  ui.content.scrollTop = 0;
  // The full clip follows in a moment; its beginning is already here.
  if (clip.kind === 'image') showContent('content picture', []);
  else showText(clip, clip.preview);
  if (swap) void play($('card'), 'swap', 120);
}

function showAge(clip: Clip): void {
  const when = ago(clip.usedAt, Date.now());
  $('card-meta').textContent = when === 'now' ? 'Used just now' : `Used ${when}`;
}

/** The window can stay open for hours, so "5m ago" has to move on. */
export function refreshTimes(): void {
  drawRows();
  const clip = clips[selected];
  if (clip) showAge(clip);
}

export function showDetail(clip: Clip, detail: Detail): void {
  if (detail.type === 'image') {
    const image = new Image(detail.width, detail.height);
    image.alt = `Copied image, ${detail.width} by ${detail.height} pixels`;
    image.src = detail.url;
    showContent('content picture', [image]);
    return;
  }
  showText(clip, detail.text);
  const hidden = detail.totalChars - [...detail.text].length;
  if (hidden > 0) {
    const more = document.createElement('span');
    more.className = 'more';
    more.textContent = `…and ${count(hidden, 'more character', 'more characters')}. Paste includes all of it.`;
    ui.content.append(more);
  }
}

function showText(clip: Clip, text: string): void {
  const words = document.createElement('div');
  words.textContent = text;
  if (clip.kind !== 'color') return showContent('content', [words]);
  const fill = document.createElement('div');
  fill.className = 'swatch-fill';
  fill.style.background = text.trim();
  showContent('content swatch', [fill, words]);
}

function showContent(className: string, children: Node[]): void {
  ui.content.className = className;
  ui.content.replaceChildren(...children);
}

let emptyQuery: string | null = null;

/** `query` is what was searched for, or null when there are clips to show. */
export function showEmpty(query: string | null): void {
  emptyQuery = query;
  const empty = $('empty');
  empty.hidden = query === null;
  ui.window.classList.toggle('bare', query !== null);
  $('card').toggleAttribute('inert', query !== null);
  ui.search.setAttribute('aria-expanded', String(query === null));
  if (query === null) return;
  const searching = query !== '';
  $('empty-icon').replaceChildren(searching ? sprite('glass', 6, PALETTE.s) : sprite('chest', 8));
  $('empty-title').textContent = searching ? `No clips match “${query}”` : 'Your chest is empty';
  $('empty-text').textContent = searching
    ? 'Try fewer letters, or clear the search to see everything.'
    : ui.resume.hidden
      ? 'Copy text or an image in any app and it lands here.'
      : 'Capture is paused, so what you copy is not saved.';
  ui.clearSearch.hidden = !searching;
}

/* Footer */

let toastTimer = 0;

export interface Toast {
  text: string;
  kind?: 'done' | 'problem';
  undo?: boolean;
  /** How long it stays. Leave out to keep it until the window closes. */
  ms?: number;
  onEnd?: () => void;
}

export function showToast({ text, kind = 'done', undo = false, ms, onEnd }: Toast): void {
  const toast = $('toast');
  clearTimeout(toastTimer);
  ui.undo.hidden = !undo;
  toast.classList.toggle('problem', kind === 'problem');
  toast.classList.remove('counting');
  void toast.offsetWidth;
  toast.classList.add('shown');
  $('toast-text').textContent = text; // After it shows, or screen readers miss it.
  if (ms === undefined) return;
  if (undo) {
    toast.style.setProperty('--time', `${ms}ms`);
    toast.classList.add('counting');
  }
  toastTimer = window.setTimeout(() => {
    hideToast();
    onEnd?.();
  }, ms);
}

/** With `only`, leaves any other message alone. */
export function hideToast(only?: string): void {
  if (only !== undefined && $('toast-text').textContent !== only) return;
  clearTimeout(toastTimer);
  $('toast').classList.remove('shown');
}

export function showStatus({ paused }: Status): void {
  ui.resume.hidden = !paused;
  $('count').hidden = paused;
  showEmpty(emptyQuery); // Its words depend on whether capture is paused.
}
