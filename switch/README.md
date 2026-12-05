# Building for Nintendo Switch and Windows

From the repository root, install the Rust target and run the build with Docker and [WABT 1.0.39 for Windows](https://github.com/WebAssembly/wabt/releases/tag/1.0.39).

    rustup target add wasm32-unknown-unknown
    .\switch\build.ps1 -WabtRoot 'C:\path\wabt-1.0.39' -Windows

The devkitPro image supplies the Nintendo Switch toolchain. The optional `-Windows` flag builds the shared SDL interface with MinGW-w64 and adds the required SDL libraries. Both packages bundle the original violet sky and icons from `switch/assets/public-art`. To regenerate the artwork, run `python -B switch/assets/build_public_art.py` with Pillow installed. Item, song, bottle, and mask illustrations are packed from the project’s `redesign-icons.png`, `song-redesigns.png`, `bottle-redesigns.png`, and `mask-redesigns.png` sheets in `switch/assets`. The sky uses seeded noise, the green rupee uses hand-drawn pixel facets, and the four custom Great Fairy upgrade icons come from `switch/assets/fairy-upgrades.png`.

- Switch output: `switch/dist/TerminaTracker.nro`
- Windows output: `switch/dist/TerminaTracker-Windows-x64.zip`

The app uses the system font. The Rust detector compiles to WebAssembly, which wasm2c converts to C for both builds. A game installation is unnecessary to build or run the tracker.

## Optional local artwork

For a local appearance override, place the PNG files in an `art/` folder beside the EXE or NRO. The tracker reads them at startup and uses the bundled original artwork when any optional file is absent or invalid. Local overrides are excluded from the release packages.

| File | Size |
| --- | --- |
| `item-icons.png` | 252 × 1764 (legacy 252 × 1722 also supported) |
| `reward-icons.png` | 320 × 192 |
| `rupee.png` | 341 × 341 |
| `background.png` | Up to 2048 × 2048 |

For the native storage test, build the app first, then run from the repository root:

    docker run --rm --mount "type=bind,source=$((Get-Location).Path),target=/workspace,readonly" -w /workspace/switch devkitpro/devkita64:20260219 bash tests/storage_test.sh

The storage test copies the synthetic JSON fixtures into a temporary directory. It checks save discovery, backup selection, malformed files, and the reports in both languages.
