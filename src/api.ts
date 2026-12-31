import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { Clip } from './picker';

export type Detail =
  | { type: 'text'; text: string; totalChars: number }
  | { type: 'image'; url: string; width: number; height: number };

export interface Status {
  paused: boolean;
  hotkeyOk: boolean;
  /** The last copy could not be saved. */
  saveFailed: boolean;
  /** The history file was damaged and a new one was started. */
  historyDamaged: boolean;
}

/** The edge or corner of the window that is being dragged. */
export type Edge = Parameters<ReturnType<typeof getCurrentWindow>['startResizeDragging']>[0];

export type StashEvent = 'opened' | 'close' | 'clips-changed' | 'ask-clear' | 'status-changed';

const app = {
  list: (query: string) => invoke<Clip[]>('list_clips', { query }),
  detail: (id: number) => invoke<Detail | null>('clip_detail', { id }),
  paste: (id: number) => invoke<void>('paste_clip', { id }),
  setPinned: (id: number, pinned: boolean) => invoke<void>('set_pinned', { id, pinned }),
  remove: (id: number) => invoke<void>('remove_clip', { id }),
  restore: (id: number) => invoke<void>('restore_clip', { id }),
  forgetRemoved: () => invoke<void>('forget_removed'),
  clearHistory: () => invoke<number>('clear_history'),
  status: () => invoke<Status>('status'),
  setPaused: (paused: boolean) => invoke<void>('set_paused', { paused }),
  hide: () => invoke<void>('hide_window'),
  startDrag: () => getCurrentWindow().startDragging(),
  startResize: (edge: Edge) => getCurrentWindow().startResizeDragging(edge),
  ready: () => invoke<void>('window_ready'),
  /** `opened` tells whether the window was hidden before. */
  on: (event: StashEvent, run: (wasHidden?: boolean) => void) =>
    listen<boolean>(event, ({ payload }) => run(payload)).then(() => undefined),
};

export type Api = typeof app;

/** In a plain browser during development there is no Rust side, so sample clips stand in for it. */
export const api: Api =
  import.meta.env.DEV && !('__TAURI_INTERNALS__' in window) ? (await import('./sample')).sample : app;
