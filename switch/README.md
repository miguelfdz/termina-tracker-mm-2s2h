# Building for Nintendo Switch and Windows

From the repository root, install the Rust target and run the build with Docker and [WABT 1.0.39 for Windows](https://github.com/WebAssembly/wabt/releases/tag/1.0.39).

    rustup target add wasm32-unknown-unknown
    .\switch\build.ps1 -WabtRoot 'C:\path\wabt-1.0.39' -Windows

The devkitPro image supplies the Nintendo Switch toolchain. The optional `-Windows` flag builds the shared SDL interface with MinGW-w64 and adds the required SDL libraries. Both packages use built-in line art and the original project icon.

- Switch output: `switch/dist/TerminaTracker.nro`
- Windows output: `switch/dist/TerminaTracker-Windows-x64.zip`

The app uses the system font. The Rust detector compiles to WebAssembly, which wasm2c converts to C for both builds. A game installation is unnecessary to build or run the tracker.

For the native storage test, build the app first, then run from the repository root:

    docker run --rm --mount "type=bind,source=$((Get-Location).Path),target=/workspace,readonly" -w /workspace/switch devkitpro/devkita64:20260219 bash tests/storage_test.sh

The storage test copies the synthetic JSON fixtures into a temporary directory. It checks save discovery, backup selection, malformed files, and the reports in both languages.
