# Stash

Clipboard history for Windows 11 in pixel art. Copy as usual, press **Ctrl+Alt+V**, pick a clip, press **Enter**: it is pasted into the app you came from.

| Key | Does |
| --- | --- |
| Type | Search |
| Up, Down, Page Up, Page Down, Ctrl+Home, Ctrl+End | Choose |
| Enter | Paste |
| Ctrl+P | Pin or unpin |
| Delete | Remove (Undo for 6 seconds, Ctrl+Z) |
| Esc | Close |
| Drag the top bar | Move the window |
| Drag an edge or corner | Resize the window |

The window stays open, on top of other windows, until you close it: Esc, the X button, or Ctrl+Alt+V while you are in it. Pasting closes it too. It opens again with the size and place you gave it.

Right-click the tray icon to pause capture, clear the history, start with Windows, or quit.

Stash keeps the latest 1,000 clips and every pinned one in `%LOCALAPPDATA%\com.stash.clipboard`. The history stays on your PC and is not encrypted. Copies that a password manager marks as private are never saved.

## Build

Needs Node.js, Rust and the Visual Studio C++ build tools.

```powershell
npm install
npx tauri dev      # run it
npx tauri build    # make the installer
npm test
cargo test --manifest-path src-tauri/Cargo.toml
```

Set `STASH_DATA_DIR` to a scratch folder to try things without touching your own history. If linking fails with `LNK1104`, the folder path is too long: set `CARGO_TARGET_DIR` to a short one.

`npm run dev` alone opens the window in a browser with sample clips.
