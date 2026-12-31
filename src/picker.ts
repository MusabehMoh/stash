/** Which clip is selected, and what each key does. Knows nothing about drawing. */

export type Kind = 'text' | 'link' | 'code' | 'color' | 'image';

export interface Clip {
  id: number;
  kind: Kind;
  preview: string;
  pinned: boolean;
  usedAt: number;
}

export class Picker {
  clips: Clip[] = [];
  index = -1;

  get selected(): Clip | null {
    return this.clips[this.index] ?? null;
  }

  /** Results of a new search: start again from the best match. */
  show(clips: Clip[]): void {
    this.clips = clips;
    this.index = clips.length ? 0 : -1;
  }

  /** Same search, changed history: stay on the clip the user is looking at. */
  refresh(clips: Clip[]): void {
    const id = this.selected?.id;
    this.clips = clips;
    const place = clips.findIndex((clip) => clip.id === id);
    if (place >= 0) this.index = place;
    else this.move(0);
  }

  move(by: number): void {
    this.index = Math.min(Math.max(this.index + by, 0), this.clips.length - 1);
  }

  jump(to: 'first' | 'last'): void {
    this.move(to === 'first' ? -this.clips.length : this.clips.length);
  }

  select(id: number): void {
    const index = this.clips.findIndex((clip) => clip.id === id);
    if (index >= 0) this.index = index;
  }
}

export interface KeyInfo {
  key: string;
  ctrl: boolean;
  alt: boolean;
  /** An input method is composing text, so keys belong to it. */
  composing: boolean;
  /** Nothing in the search box is selected or follows the caret. */
  caretAtEnd: boolean;
  /** An Undo message is on screen. */
  undoOffered: boolean;
}

export type Action =
  | { type: 'move'; by: 1 | -1 }
  | { type: 'page'; by: 1 | -1 }
  | { type: 'jump'; to: 'first' | 'last' }
  | { type: 'paste' }
  | { type: 'pin' }
  | { type: 'remove' }
  | { type: 'undo' }
  | { type: 'close' };

export function actionFor(key: KeyInfo): Action | null {
  if (key.composing || key.alt) return null;
  const { ctrl } = key;
  switch (key.key) {
    case 'ArrowDown':
      return { type: 'move', by: 1 };
    case 'ArrowUp':
      return { type: 'move', by: -1 };
    case 'PageDown':
      return { type: 'page', by: 1 };
    case 'PageUp':
      return { type: 'page', by: -1 };
    case 'Home':
      return ctrl ? { type: 'jump', to: 'first' } : null;
    case 'End':
      return ctrl ? { type: 'jump', to: 'last' } : null;
    case 'Enter':
      return { type: 'paste' };
    case 'Escape':
      return { type: 'close' };
    case 'p':
    case 'P':
      return ctrl ? { type: 'pin' } : null;
    case 'Delete':
      return key.caretAtEnd ? { type: 'remove' } : null;
    case 'z':
    case 'Z':
      return ctrl && key.undoOffered ? { type: 'undo' } : null;
    default:
      return null;
  }
}
