<p align="center">
  <img src="switch/assets/TerminaTracker.jpg" width="180" height="180" alt="Termina Tracker cover with an open journal, Majora’s Mask, and a gold border">
</p>

# Termina Tracker

English · [Español](README.es.md)

Termina Tracker is an independent fan utility for vanilla **Majora's Mask saves from 2Ship2Harkinian**. It reads `2S2H_SAVE` v7 JSON files in read-only mode and shows what you have collected, what is missing, and what the save cannot confirm. It runs on Windows x64 and Nintendo Switch. English is the startup language, and Spanish is available in the app.

## Preview

Windows screenshots with a demo save and the redesigned icons.

**Progress journal**

![Progress journal showing missing Pieces of Heart by region, progress counters, and an open hint with requirements](docs/screenshots/windows-progress-journal.png)

<details>
<summary>Save picker and song checklist</summary>

**Save picker**

![Demo save profile with health, rupees, collection totals, boss remains, and Great Fairy rewards](docs/screenshots/windows-save-picker.png)

**Song checklist**

![Songs category with redesigned song icons and collected and missing states](docs/screenshots/windows-songs.png)

</details>

## Downloads

Download the matching file from [GitHub Releases](https://github.com/miguelfdz/termina-tracker-mm-2s2h/releases/latest). The public builds use the supplied Termina Tracker cover, an original violet sky, and original in-app illustrations. They contain no game assets, ROMs, or personal saves.

Browse the [individual project icons](switch/assets/icons/).

| Platform | File | Installation |
| --- | --- | --- |
| Windows x64 | `TerminaTracker-Windows-x64.zip` | Extract the whole archive and run `TerminaTracker.exe`. Press **O** to open a save JSON or drag a file or folder into the window. |
| Nintendo Switch | `TerminaTracker.nro` | Copy it to `/switch/TerminaTracker/TerminaTracker.nro` on your SD card and launch it from Homebrew Menu. The picker searches under `/switch`. |

## Progress journal

- Tracks 52 Pieces of Heart, four boss Heart Containers, and 57 checks for songs, masks, bottles, equipment, Great Fairies, and Spider Houses.
- Groups Pieces of Heart by region, with a suggested order and color-coded counts.
- Uses ✓ for collected, red × for missing, and ? for unknown. Collected checks are hidden by default.
- Shows optional hints, including equipment requirements and steps. The tracker evaluates the new-cycle and owl snapshots separately and reports which one it used.

| Action | Windows | Switch |
| --- | --- | --- |
| Select a save or check | ↑ / ↓ | ↑ / ↓ or stick |
| Open the selected save | Enter | A |
| Open a save by path | O or drag and drop | Y in the picker |
| Rescan for saves | F5 | X in the picker |
| Change journal category | ← / → | L / R |
| Switch language | F2 or ES / EN | Minus (−) |
| Show or hide collected checks | Y | Y |
| Show or hide a hint | X | X |
| Scroll a long hint | PgUp / PgDn | ZL / ZR |
| Return to the save picker | Esc | B |

See the [build guide](switch/README.md), [validation notes](VALIDATION.md), and source-backed [health](HEART_RULES.md) and [progress](PROGRESS_RULES.md) rules. For the command-line detector, run `cargo run --locked -- <save.json>`.

## Why Rust?

Termina Tracker started as a small Rust script. Rust lets us use typed save data and test the reward rules independently of the interface, including when the save is incomplete or conflicting.

Windows and Nintendo Switch use the same Rust detector. The build compiles it to WebAssembly, translates it to C with `wasm2c`, and links the generated code into the SDL app on both platforms. See the [build guide](switch/README.md).

[Third-party notices](THIRD_PARTY_NOTICES.txt) accompany the binaries.
