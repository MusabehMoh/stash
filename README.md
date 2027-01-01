<p align="center">
  <img src="docs/images/banner.svg" width="100%" alt="CopyLoot: clipboard history for Windows. Copied clips drop into a pixel-art treasure chest.">
</p>

<p align="center">
  <a href="https://github.com/MusabehMoh/copyloot/releases/latest"><img src="https://img.shields.io/github/v/release/MusabehMoh/copyloot?style=flat-square&label=release&labelColor=14142b&color=ffd36b" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-74e3bc?style=flat-square&labelColor=14142b" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/Windows-11-7fa2ff?style=flat-square&labelColor=14142b" alt="Windows 11">
  <img src="https://img.shields.io/badge/Rust-ff8577?style=flat-square&logo=rust&logoColor=ff8577&labelColor=14142b" alt="Built with Rust">
  <img src="https://img.shields.io/badge/Tauri-2-8d6be0?style=flat-square&logo=tauri&labelColor=14142b" alt="Built with Tauri 2">
</p>

<p align="center">
  <a href="https://github.com/MusabehMoh/copyloot/stargazers"><img src="https://img.shields.io/github/stars/MusabehMoh/copyloot?style=flat-square&logo=github&logoColor=f4f7ff&labelColor=14142b&color=ffd36b" alt="GitHub stars"></a>
  <a href="https://github.com/MusabehMoh/copyloot/forks"><img src="https://img.shields.io/github/forks/MusabehMoh/copyloot?style=flat-square&logo=github&logoColor=f4f7ff&labelColor=14142b&color=7fa2ff" alt="GitHub forks"></a>
  <a href="https://github.com/MusabehMoh/copyloot/releases"><img src="https://img.shields.io/github/downloads/MusabehMoh/copyloot/total?style=flat-square&labelColor=14142b&color=74e3bc" alt="Downloads"></a>
  <a href="https://github.com/MusabehMoh/copyloot/issues"><img src="https://img.shields.io/github/issues/MusabehMoh/copyloot?style=flat-square&labelColor=14142b&color=ff8577" alt="Open issues"></a>
  <a href="https://github.com/MusabehMoh/copyloot/commits/main"><img src="https://img.shields.io/github/last-commit/MusabehMoh/copyloot?style=flat-square&labelColor=14142b&color=8b96d6" alt="Last commit"></a>
</p>

<p align="center">
  Copy as usual. Press <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>V</kbd>, pick a clip, press <kbd>Enter</kbd>.<br>
  It is pasted into the app you came from.
</p>

<p align="center">
  <a href="https://github.com/MusabehMoh/copyloot/releases/latest"><img src="docs/images/download.svg" width="260" alt="Download for Windows"></a>
</p>

<p align="center">
  <img src="docs/images/demo.gif" width="760" alt="A tour of CopyLoot: opening it, choosing, searching, pinning, removing, undoing and pasting clips.">
</p>

## What it keeps

| | | |
| :---: | --- | --- |
| <img src="docs/images/icon-text.svg" width="30" alt=""> | **Text** | Shown in full beside the list |
| <img src="docs/images/icon-link.svg" width="30" alt=""> | **Links** | Easy to tell apart from other text |
| <img src="docs/images/icon-code.svg" width="30" alt=""> | **Code** | With its line breaks and indents |
| <img src="docs/images/icon-color.svg" width="30" alt=""> | **Colors** | `#FF8577` shows as the color it is |
| <img src="docs/images/icon-image.svg" width="30" alt=""> | **Images** | With a preview |
| <img src="docs/images/icon-pin.svg" width="24" alt=""> | **Pinned clips** | Stay at the top until you unpin them |

It keeps the latest 1,000 clips and every pinned one, also after a restart.

## A closer look

<table>
  <tr>
    <td width="50%"><img src="docs/images/search.png" alt="Two links found by typing http"><br><b>Type to find it.</b> No need to click the search box first.</td>
    <td width="50%"><img src="docs/images/image.png" alt="A copied image with its preview"><br><b>See before you paste.</b> Images included.</td>
  </tr>
  <tr>
    <td><img src="docs/images/color.png" alt="A copied color code shown as a swatch"><br><b>Colors look like colors.</b> Copy a code, see the swatch.</td>
    <td><img src="docs/images/undo.png" alt="A message with an Undo button after removing a clip"><br><b>Removed the wrong one?</b> Undo it within 6 seconds.</td>
  </tr>
</table>

<p align="center">
  <img src="docs/images/window.png" width="760" alt="The CopyLoot window with a list of clips and the chosen one in full"><br>
  <b>Any size, anywhere.</b> Drag the edges or the top bar. CopyLoot remembers both.
</p>

## Keys

| Press | To |
| --- | --- |
| <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>V</kbd> | Open CopyLoot, or close it while you are in it |
| Any letters | Search |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>PgUp</kbd> <kbd>PgDn</kbd> <kbd>Ctrl</kbd> <kbd>Home</kbd> <kbd>Ctrl</kbd> <kbd>End</kbd> | Choose a clip |
| <kbd>Enter</kbd> | Paste it |
| <kbd>Ctrl</kbd> <kbd>P</kbd> | Pin or unpin it |
| <kbd>Del</kbd> | Remove it |
| <kbd>Ctrl</kbd> <kbd>Z</kbd> | Undo, for 6 seconds |
| <kbd>Esc</kbd> | Close |

CopyLoot stays open on top of other windows until you close it or paste. Right-click its tray icon to pause capture, clear the history, start with Windows, or quit.

## Install

1. Download the installer from the [latest release](https://github.com/MusabehMoh/copyloot/releases/latest).
2. Run it. It is not signed, so Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**.
3. Copy something and press <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>V</kbd>.

<p align="center">
  <img src="docs/images/installer.png" width="504" alt="The first page of the CopyLoot installer, with the treasure chest">
</p>

**Coming from Stash?** CopyLoot is its new name. It brings your clips over the first time it starts. Once you see them there:

1. Quit Stash from its tray icon. Until then, <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>V</kbd> still opens Stash.
2. Uninstall Stash with **Delete the application data** ticked. Otherwise a copy of your old history stays in `%LOCALAPPDATA%\com.stash.clipboard`.
3. If Stash started with Windows, turn that on again from the tray icon of CopyLoot.

## Privacy

CopyLoot saves the text, links, code, colors and images you copy, so you can paste them again.

- The history stays on your PC, in `%LOCALAPPDATA%\com.copyloot.clipboard`. CopyLoot doesn't send it anywhere, and has no accounts, ads or tracking.
- It keeps your pinned clips and the latest 1,000 others. Remove one with <kbd>Del</kbd>, or right-click the tray icon to clear the history or pause saving. Clearing keeps pinned clips.
- Copies that a password manager marks as private are never saved.
- The history is not encrypted, so anyone who can use your Windows account can read it.

## Build it yourself

You need Node.js, Rust and the Visual Studio C++ build tools.

```powershell
npm install
npx tauri dev      # run it
npx tauri build    # make the installer
npm test
cargo test --manifest-path src-tauri/Cargo.toml
```

`npm run dev` alone opens the window in a browser with sample clips. `npm run banner` and `npm run installer-art` redraw the art on this page and in the installer from the app's own sprites.

Set `COPYLOOT_DATA_DIR` to a scratch folder to try things without touching your own history. If linking fails with `LNK1104`, the folder path is too long: set `CARGO_TARGET_DIR` to a short one.

## Like it?

[Give it a star](https://github.com/MusabehMoh/copyloot) so others can find it. Found a bug or have an idea? [Open an issue](https://github.com/MusabehMoh/copyloot/issues).

## License

[MIT](LICENSE). The fonts, [Departure Mono](https://departuremono.com) and [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans), have their own [open licenses](licenses).
