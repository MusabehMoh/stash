# Stash: clipboard history for Windows 11

## Intent
Windows' own history (Win+V) keeps 25 items, has no real search and forgets unpinned items on restart.
Stash remembers what was copied, finds it fast and pastes it back without leaving the keyboard.

## Goals
- Ctrl+Alt+V opens the window anywhere. Type to filter, arrows to choose, Enter pastes into the previous app. Esc, the X button or the hotkey closes. Clicking another app leaves the window open.
- The window can be moved by its top bar and resized by its edges, down to 656 × 424. It keeps the size and place the user gave it. Until then it opens in the middle of the screen with the pointer.
- Saves text and images. History survives restarts. Copying the same thing again moves it to the top.
- Keeps the latest 1,000 unpinned clips. Pinned clips never expire.
- Tray menu: Open, Pause capture, Clear history, Start with Windows (off by default), Quit.
- Skips anything marked private by the app it came from (password managers).
- Pixel-art look that is crisp, calm and smooth.

## Non-goals
Cloud sync, copying files, rich text formatting, encryption of the history file, other operating systems.

## Anti-goals
- Losing or altering what the user copied.
- Decoration that slows down finding a clip. The window must accept typing at once, even mid-animation.
- Any network access.

## Approaches
| Way | Trade-off |
|---|---|
| **Tauri 2, plain TypeScript (picked)** | Polished animated window with little code. Uses the WebView2 already in Windows. |
| egui | Pure Rust, but custom pixel art, text input and motion take far more work. |
| Direct Win32 | Smallest program, slowest to build and change. |

The user approved Tauri and the behaviour above, then asked for a pixel-art look.

## Look
Concept: the clipboard as a 16-bit game inventory. The treasure chest is the one bold element.
- Colour: ink `#14142B`, night `#1F2040`, dusk `#2B2E5A`, ridge `#3D4280`, fog `#D5DEF8`, butter `#FFD36B` (selection only), with coral for pins and removal and mint for success.
- Type: Pixelify Sans for the name and headings, Departure Mono for everything read. Both are OFL and bundled, so nothing loads from the web.
- Every sprite is drawn on a pixel grid and scaled by whole device pixels, so it stays sharp at 125% and 150% display scaling.
- Motion: on open, the chest opens once and clips pop in. After that, things move only in answer to the user: the selection glides (140 ms), a new clip drops in, removal collapses, paste flashes. Only `transform` and `opacity` animate. Windows' reduced-motion setting turns it off.
- Layout: list on the left (prototype B), item card with the full clip on the right (prototype A). Chosen by the user from `prototype/`, because rows can be read while scanning and the card shows the whole clip before pasting.

## Behaviour details
- Remove acts at once and offers Undo for 6 seconds. Clear history asks first and keeps pinned clips.
- Clips over 1 MB of text or 20 MB of image data are skipped.
- Kinds shown: text, link, code, colour, image. The kind only affects the icon and preview, never the content.
- Pasting into a program running as administrator is blocked by Windows. The clip is still on the clipboard, so Ctrl+V works there.
- If Ctrl+Alt+V is taken by another program, Stash says so and still opens from the tray.
- History lives in the user's app data folder, unencrypted.

## Modules
| Module | Interface |
|---|---|
| `store` (Rust) | record, list, get, pin, remove, restore, clear. Hides SQLite, duplicates and the 1,000 limit. |
| `classify` (Rust) | text in, kind out |
| `privacy` (Rust) | clipboard format markers in, keep or skip out |
| `clipboard` (Rust) | Windows change notifications, reading and writing |
| `paste` (Rust) | remembers the previous window, returns to it, sends Ctrl+V |
| `picker` (TypeScript) | selection and keyboard state, no drawing |
| `view` (TypeScript) | sprites, drawing and motion |

## Where automated tests go
| Seam | Catches | Misses |
|---|---|---|
| `store` against a real temporary database | lost, duplicated or wrongly expired clips, bad search | nothing about Windows |
| `classify` | wrong icons | taste |
| `privacy` | saving a password marked private | apps that do not mark their passwords |
| `picker` | wrong clip chosen after filtering, removal or arrow keys | how it looks |

Clipboard capture, hotkey, paste, tray and the look are checked by running the real app.

## Left to the builder
Library versions, file layout, exact sprite drawings, spacing and window size.
