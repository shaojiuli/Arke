# Run from the Arke source tree with PowerShell 7 in an x64 MSVC environment.
[CmdletBinding()]
param(
    [string]$OutputDirectory = (Join-Path $PSScriptRoot 'target\packages')
)
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $env:ARKE_CHANNEL = 'dev'
    $env:ARKE_RELEASES_REPO = ''
    $env:CARGO_INCREMENTAL = '0'
    $env:CARGO_PROFILE_RELEASE_LTO = 'off'
    $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '64'
    $env:CARGO_PROFILE_RELEASE_OPT_LEVEL = '1'
    if (!$env:GPUI_FXC_PATH) { $env:GPUI_FXC_PATH = (Get-Command fxc.exe).Source }
    cargo build --release --locked --bin arke
    if ($LASTEXITCODE) { throw 'Release build failed' }
    $exe = (Resolve-Path 'target\release\arke.exe').Path
    $bytes = [IO.File]::ReadAllBytes($exe)
    $pe = [BitConverter]::ToInt32($bytes, 60)
    if ([BitConverter]::ToUInt16($bytes, $pe+4) -ne 0x8664) { throw 'Expected x64 Windows binary' }
    $ascii = [Text.Encoding]::ASCII.GetString($bytes)
    if ($ascii.Contains('src/shaders.hlsl') -or $ascii.Contains('D3DCompileFromFile') -or !$ascii.Contains('DXBC')) {
        throw 'Expected embedded DirectX shaders. Do not distribute a debug build.'
    }
    $out = [IO.Directory]::CreateDirectory($OutputDirectory).FullName
    $zip = Join-Path $out 'Arke-Notes-0.14.1-2-windows-x64.zip'
    $archive = [IO.Compression.ZipFile]::Open($zip,'Create')
    try {
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive,$exe,'Arke-Notes/arke.exe')
        foreach ($file in 'LICENSE','NOTICE','THIRD_PARTY_LICENSES.md','ARKE-NOTES.md') {
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive,(Resolve-Path $file).Path,"Arke-Notes/$file")
        }
        [void]$archive.CreateEntry('Arke-Notes/data/windows-integration.enabled')
    } finally { $archive.Dispose() }
    $digest = (Get-FileHash $zip).Hash.ToLowerInvariant()
    "$digest  $([IO.Path]::GetFileName($zip))" | Set-Content "$zip.sha256" -Encoding ascii
    Get-Item $zip,"$zip.sha256"
} finally { Pop-Location }

