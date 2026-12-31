import { expect, test } from 'vitest';
import { actionFor, Picker, type Clip, type KeyInfo } from './picker';

const clips = (...ids: number[]): Clip[] =>
  ids.map((id) => ({ id, kind: 'text', preview: `clip ${id}`, pinned: false, usedAt: id }));

const press = (key: string, more: Partial<KeyInfo> = {}) =>
  actionFor({ key, ctrl: false, alt: false, composing: false, caretAtEnd: true, undoOffered: false, ...more });

test('a new search selects the first clip', () => {
  const picker = new Picker();
  picker.show(clips(5, 4, 3));
  expect(picker.selected?.id).toBe(5);
  picker.show([]);
  expect(picker.selected).toBeNull();
});

test('moving stops at both ends', () => {
  const picker = new Picker();
  picker.show(clips(3, 2, 1));
  picker.move(1);
  expect(picker.selected?.id).toBe(2);
  picker.move(7);
  expect(picker.selected?.id).toBe(1);
  picker.move(-7);
  expect(picker.selected?.id).toBe(3);
});

test('jumping and selecting go straight to a clip', () => {
  const picker = new Picker();
  picker.show(clips(3, 2, 1));
  picker.jump('last');
  expect(picker.selected?.id).toBe(1);
  picker.jump('first');
  expect(picker.selected?.id).toBe(3);
  picker.select(2);
  expect(picker.selected?.id).toBe(2);
  picker.select(99);
  expect(picker.selected?.id).toBe(2);
});

test('a clip arriving above does not change the selection', () => {
  const picker = new Picker();
  picker.show(clips(3, 2, 1));
  picker.select(2);
  picker.refresh(clips(4, 3, 2, 1));
  expect(picker.clips[0]?.id).toBe(4);
  expect(picker.selected?.id).toBe(2);
});

test('removing a clip selects the one that took its place', () => {
  const picker = new Picker();
  picker.show(clips(3, 2, 1));
  picker.select(2);
  picker.refresh(clips(3, 1));
  expect(picker.selected?.id).toBe(1);
  picker.refresh(clips(3));
  expect(picker.selected?.id).toBe(3);
  picker.refresh([]);
  expect(picker.selected).toBeNull();
  picker.refresh(clips(8));
  expect(picker.selected?.id).toBe(8);
});

test('keys choose, paste, pin and close', () => {
  expect(press('ArrowDown')).toEqual({ type: 'move', by: 1 });
  expect(press('ArrowUp')).toEqual({ type: 'move', by: -1 });
  expect(press('PageDown')).toEqual({ type: 'page', by: 1 });
  expect(press('PageUp')).toEqual({ type: 'page', by: -1 });
  expect(press('Home', { ctrl: true })).toEqual({ type: 'jump', to: 'first' });
  expect(press('End', { ctrl: true })).toEqual({ type: 'jump', to: 'last' });
  expect(press('Enter')).toEqual({ type: 'paste' });
  expect(press('P', { ctrl: true })).toEqual({ type: 'pin' });
  expect(press('Escape')).toEqual({ type: 'close' });
});

test('editing the search text is left to the search box', () => {
  expect(press('p')).toBeNull();
  expect(press('Home')).toBeNull();
  expect(press('Delete')).toEqual({ type: 'remove' });
  expect(press('Delete', { caretAtEnd: false })).toBeNull();
  expect(press('z', { ctrl: true })).toBeNull();
  expect(press('z', { ctrl: true, undoOffered: true })).toEqual({ type: 'undo' });
});

test('keys are left alone while composing or typing with AltGr', () => {
  expect(press('Enter', { composing: true })).toBeNull();
  expect(press('ArrowDown', { composing: true })).toBeNull();
  expect(press('p', { ctrl: true, alt: true })).toBeNull();
});
