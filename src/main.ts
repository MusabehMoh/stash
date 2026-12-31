/** Connects keys and clicks to the history, and the history to the screen. */
import { api, type Edge, type Status } from './api';
import { count } from './format';
import { actionFor, Picker, type Action, type Clip } from './picker';
import * as view from './view';

const { ui } = view;
const UNDO_MS = 6000;

const picker = new Picker();
let isOpen = false;
let openings = 0;
let removed: number[] = [];

/* Loading clips */

let request = 0;
let newSearch = true;
let loading: Promise<void> = Promise.resolve();

/** Asks for the clips again. Only the latest answer counts. */
function load(glide: boolean): void {
  const mine = ++request;
  const query = ui.search.value;
  loading = api.list(query).then(
    (clips) => {
      if (mine !== request) return;
      const before = picker.selected;
      if (newSearch) picker.show(clips);
      else picker.refresh(clips);
      newSearch = false;
      view.showEmpty(clips.length ? null : query);
      view.showClips(clips, picker.index, glide);
      if (picker.selected) showSelected(picker.selected, before, glide);
    },
    (error) => {
      if (mine === request) report(error);
    },
  );
}

function search(): void {
  newSearch = true;
  load(false);
}

/** Resolves when no newer search is on its way, so Enter pastes what the user searched for. */
async function settled(): Promise<void> {
  let seen;
  do {
    seen = loading;
    await seen;
  } while (seen !== loading);
}

/* Selection */

let detailRequest = 0;

/** `fade` is off while clips race past, or the card would only ever show the start of its fade. */
function showSelected(clip: Clip, before: Clip | null, fade: boolean): void {
  const changed = clip.id !== before?.id;
  if (!changed && clip.pinned === before?.pinned && clip.usedAt === before?.usedAt) return;
  view.showCard(clip, changed && fade);
  const mine = ++detailRequest;
  // Images are large. While the user runs past them with a held key, load none.
  setTimeout(
    () => {
      if (mine !== detailRequest) return;
      api.detail(clip.id).then((detail) => {
        if (detail && mine === detailRequest) view.showDetail(clip, detail);
      }, report);
    },
    clip.kind === 'image' ? 60 : 0,
  );
}

function choose(change: () => void, glide = true): void {
  const before = picker.selected;
  change();
  view.select(picker.index, glide && !view.calm());
  if (picker.selected) showSelected(picker.selected, before, glide);
}

/* Actions */

let busy = false;

/** Runs one change at a time and shows what went wrong, if anything. */
async function change(run: (clip: Clip) => Promise<void>): Promise<void> {
  if (busy) return;
  busy = true;
  try {
    await settled();
    if (picker.selected) await run(picker.selected);
  } catch (error) {
    report(error);
  } finally {
    busy = false;
  }
}

const paste = () =>
  change(async (clip) => {
    const opening = openings;
    isOpen = false; // If it is opened again meanwhile, it starts afresh.
    view.flashPaste();
    await view.playClose();
    try {
      await api.paste(clip.id);
      if (opening === openings) afterClose();
    } catch (error) {
      if (opening === openings) {
        isOpen = true;
        view.undoClose();
      }
      throw error;
    }
  });

const togglePin = () =>
  change(async (clip) => {
    await api.setPinned(clip.id, !clip.pinned);
    load(true);
  });

const remove = () =>
  change(async (clip) => {
    await api.remove(clip.id);
    removed.push(clip.id);
    load(true);
    view.showToast({
      text: `Removed ${count(removed.length, 'clip')}`,
      undo: true,
      ms: UNDO_MS,
      onEnd: forgetRemoved,
    });
  });

async function undo(): Promise<void> {
  const ids = removed;
  removed = [];
  view.hideToast();
  ui.search.focus();
  try {
    await Promise.all(ids.map(api.restore));
  } catch (error) {
    report(error);
  }
  load(true);
}

function forgetRemoved(): void {
  if (!removed.length) return;
  removed = [];
  api.forgetRemoved().catch(report);
}

async function clearHistory(): Promise<void> {
  ui.clearDialog.close();
  removed = [];
  try {
    const cleared = await api.clearHistory();
    view.showToast({ text: `Cleared ${count(cleared, 'clip')}`, ms: 2500 });
  } catch (error) {
    report(error);
  }
}

function report(error: unknown): void {
  // Takes the place of an Undo message, so it has to offer Undo as well.
  view.showToast({
    text: String(error),
    kind: 'problem',
    undo: removed.length > 0,
    ms: UNDO_MS,
    onEnd: forgetRemoved,
  });
}

/* Opening and closing */

async function open(wasHidden = false): Promise<void> {
  if (isOpen && !wasHidden) return; // Only brought to the front. Keep the user's search.
  isOpen = true;
  openings++;
  view.fitTextToPixels();
  view.hideToast();
  trouble = '';
  forgetRemoved();
  ui.search.value = '';
  ui.list.scrollTop = 0;
  search(); // First, so that Enter waits for it and never pastes an old selection.
  const [status] = await Promise.all([refreshStatus(), settled()]);
  reportTrouble(status);
  view.playOpen();
  ui.search.focus();
}

async function close(): Promise<void> {
  if (!isOpen) return;
  isOpen = false;
  const opening = openings;
  await view.playClose();
  if (opening !== openings) return; // Opened again while closing.
  await api.hide();
  if (opening === openings) afterClose();
}

function afterClose(): void {
  isOpen = false;
  view.hideToast();
  ui.clearDialog.close();
  forgetRemoved();
}

async function refreshStatus(): Promise<Status> {
  const status = await api.status();
  view.showStatus(status);
  return status;
}

let trouble = '';

/** Stays until the trouble is over or the window closes: the user has to do something about it. */
function reportTrouble({ saveFailed, historyDamaged, hotkeyOk }: Status): void {
  const text = saveFailed
    ? 'CopyLoot could not save your last copy. Is the disk full?'
    : historyDamaged
      ? 'Your history file was damaged. CopyLoot kept it and started a new one.'
      : hotkeyOk
        ? ''
        : 'Another program uses Ctrl+Alt+V. Open CopyLoot from its tray icon.';
  if (text === trouble) return;
  if (text) view.showToast({ text, kind: 'problem', undo: removed.length > 0 });
  else view.hideToast(trouble);
  trouble = text;
}

/* Keys and clicks */

function run(action: Action, held: boolean): void {
  switch (action.type) {
    case 'move':
      return choose(() => picker.move(action.by), !held);
    case 'page':
      return choose(() => picker.move(action.by * view.pageSize()), !held);
    case 'jump':
      return choose(() => picker.jump(action.to));
    case 'paste':
      return void paste();
    case 'pin':
      return void togglePin();
    case 'remove':
      return void remove();
    case 'undo':
      return void undo();
    case 'close':
      return void close();
  }
}

document.addEventListener('keydown', (event) => {
  if (ui.clearDialog.open) return;
  const target = event.target as HTMLElement;
  const onButton = target instanceof HTMLButtonElement;
  if (onButton && (event.key === 'Enter' || event.key === ' ')) return;
  // Reading a long clip with the keyboard: arrows and page keys scroll it.
  if (target === ui.content && /^(Arrow|Page|Home|End)/.test(event.key)) return;

  const { selectionStart, selectionEnd, value } = ui.search;
  const inSearch = target === ui.search;
  const action = actionFor({
    key: event.key,
    ctrl: event.ctrlKey,
    alt: event.altKey,
    composing: event.isComposing,
    caretAtEnd: !inSearch || (selectionStart === value.length && selectionEnd === value.length),
    undoOffered: removed.length > 0,
  });
  if (action) {
    event.preventDefault();
    // Holding a key repeats moving, but never repeats pasting, pinning or removing.
    if (!event.repeat || action.type === 'move' || action.type === 'page') run(action, event.repeat);
  } else if (!inSearch && event.key.length === 1 && !event.ctrlKey && !event.altKey && event.key !== ' ') {
    ui.search.focus(); // Typing anywhere searches.
  }
});

ui.search.addEventListener('input', search);

ui.list.addEventListener('mousedown', (event) => {
  event.preventDefault(); // Keep typing focus in the search box.
  const row = (event.target as HTMLElement).closest<HTMLElement>('.row');
  if (row) choose(() => picker.select(Number(row.dataset.id)));
});
ui.list.addEventListener('dblclick', (event) => {
  if ((event.target as HTMLElement).closest('.row')) void paste();
});

// A clicked button must not keep the focus, or Enter would press it again instead of pasting.
document.addEventListener('mousedown', (event) => {
  if ((event.target as HTMLElement).closest('button')) event.preventDefault();
});

ui.paste.addEventListener('click', () => void paste());
ui.pin.addEventListener('click', () => void togglePin());
ui.remove.addEventListener('click', () => void remove());
ui.undo.addEventListener('click', () => void undo());
ui.resume.addEventListener('click', () => void api.setPaused(false).catch(report));
ui.clearSearch.addEventListener('click', () => {
  ui.search.value = '';
  ui.search.focus();
  search();
});
ui.clearCancel.addEventListener('click', () => ui.clearDialog.close());
ui.clearConfirm.addEventListener('click', () => void clearHistory());

ui.close.addEventListener('click', () => void close());

/* Moving and resizing. Windows takes over the drag until the button is released. */

ui.head.addEventListener('mousedown', (event) => {
  if (event.button !== 0 || (event.target as HTMLElement).closest('button, .search')) return;
  event.preventDefault(); // Keep typing focus in the search box.
  api.startDrag().catch(report);
});
ui.edges.addEventListener('mousedown', (event) => {
  const edge = (event.target as HTMLElement).dataset.edge as Edge | undefined;
  if (event.button !== 0 || !edge) return;
  event.preventDefault();
  api.startResize(edge).catch(report);
});

window.addEventListener('resize', view.fitTextToPixels); // Another screen can have other scaling.
window.addEventListener('focus', view.refreshTimes);
setInterval(() => isOpen && view.refreshTimes(), 30_000);

document.addEventListener('contextmenu', (event) => event.preventDefault());

/* Start */

view.fitTextToPixels();
view.drawFixedArt();
await Promise.all([
  document.fonts.load('16px "Departure Mono"'),
  document.fonts.load('600 16px "Pixelify Sans"'),
  api.on('opened', (wasHidden) => void open(wasHidden).catch(report)),
  api.on('close', () => void close()),
  api.on('clips-changed', () => {
    if (!isOpen) return;
    load(true);
    view.chestGulps();
  }),
  api.on('ask-clear', () => {
    if (!ui.clearDialog.open) ui.clearDialog.showModal();
  }),
  api.on('status-changed', () => {
    refreshStatus().then((status) => isOpen && reportTrouble(status), report);
  }),
]);
await api.ready();
