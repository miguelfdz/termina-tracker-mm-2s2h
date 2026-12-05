[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string]$WabtRoot,
    [string]$Image = 'devkitpro/devkita64:20260219',
    [switch]$Windows
)

$ErrorActionPreference = 'Stop'
$WabtRoot = (Resolve-Path -LiteralPath $WabtRoot).Path
$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$build = Join-Path $PSScriptRoot 'build'
$wabtFiles = Join-Path $build 'wabt'
$wasm = Join-Path $PSScriptRoot 'target/wasm32-unknown-unknown/release/termina_switch_engine.wasm'
New-Item -ItemType Directory -Force $wabtFiles | Out-Null

$cargo = Get-Command cargo -ErrorAction SilentlyContinue
$cargoExe = if ($cargo) { $cargo.Source } else { Join-Path $env:USERPROFILE '.cargo/bin/cargo.exe' }
& $cargoExe build --manifest-path (Join-Path $PSScriptRoot 'Cargo.toml') --release --locked --target wasm32-unknown-unknown
if ($LASTEXITCODE -ne 0) { throw 'Rust to WebAssembly compilation failed.' }

& (Join-Path $WabtRoot 'bin/wasm2c.exe') $wasm --module-name tracker -o (Join-Path $build 'tracker.c')
if ($LASTEXITCODE -ne 0) { throw 'wasm2c translation failed.' }
Copy-Item (Join-Path $WabtRoot 'include/wasm-rt*.h') $wabtFiles
Copy-Item (Join-Path $WabtRoot 'share/wabt/wasm2c/wasm-rt-*') $wabtFiles
foreach ($name in 'wasm-rt-impl.c', 'wasm-rt-mem-impl.c') {
    $runtime = Join-Path $wabtFiles $name
    $source = Get-Content -LiteralPath $runtime -Raw
    # libnx uses the checked heap backend and has no sys/mman.h.
    $source -replace '#else\r?\n#include <sys/mman\.h>', "#elif WASM_RT_USE_MMAP`n#include <sys/mman.h>" |
        Set-Content -LiteralPath $runtime -Encoding utf8
}
$runtimeHeader = Join-Path $wabtFiles 'wasm-rt.h'
$source = Get-Content -LiteralPath $runtimeHeader -Raw
# devkitA64 newlib provides setjmp/longjmp without POSIX signal masks.
$source -replace '#ifndef _WIN32(\r?\n#define WASM_RT_(?:SETJMP_SETBUF|LONGJMP_UNCHECKED))',
    '#if !defined(_WIN32) && !defined(__SWITCH__)$1' |
    Set-Content -LiteralPath $runtimeHeader -Encoding utf8

docker run --rm --mount "type=bind,source=$repo,target=/workspace" -w /workspace/switch $Image make -j2 all
if ($LASTEXITCODE -ne 0) { throw 'devkitA64 build failed.' }
Write-Output (Join-Path $PSScriptRoot 'dist/TerminaTracker.nro')

if ($Windows) {
    docker run --rm --mount "type=bind,source=$repo,target=/workspace" -w /workspace/switch $Image bash build-windows.sh
    if ($LASTEXITCODE -ne 0) { throw 'Windows build failed.' }
    $windowsZip = Join-Path $PSScriptRoot 'dist/TerminaTracker-Windows-x64.zip'
    $windowsDir = Join-Path $PSScriptRoot 'dist/windows-x64'
    $packageFiles = 'TerminaTracker.exe', 'TerminaTracker.jpg', 'SDL2.dll', 'SDL2_image.dll', 'SDL2_ttf.dll', 'background.png', 'item-icons.png', 'reward-icons.png', 'rupee.png', 'licenses'
    $packagePaths = $packageFiles | ForEach-Object { Join-Path $windowsDir $_ }
    Compress-Archive -LiteralPath $packagePaths -DestinationPath $windowsZip -Force
    Write-Output $windowsZip
}
