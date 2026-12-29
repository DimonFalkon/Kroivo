# Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
$ErrorActionPreference = 'Stop'
$parent = [Diagnostics.Process]::GetProcessById([int]$env:KROIVO_PID)
$null = $parent.Handle
$stage = $env:KROIVO_STAGE
$root = [IO.Path]::GetDirectoryName($stage)
$package = [IO.Path]::Combine($stage, 'Kroivo-Windows')
$exe = [IO.Path]::Combine($root, 'Kroivo.exe')
$files = @('WebView2Loader.dll', 'Kroivo.exe')
$changed = @()
[Console]::WriteLine('ready')
if (!$parent.WaitForExit(30000)) { exit 1 }

try {
    foreach ($name in $files) {
        [IO.File]::Replace([IO.Path]::Combine($package, $name), [IO.Path]::Combine($root, $name), [IO.Path]::Combine($stage, $name))
        $changed += $name
    }
    [Diagnostics.Process]::Start($exe) | Out-Null
} catch {
    try {
        foreach ($name in $changed) {
            [IO.File]::Replace([IO.Path]::Combine($stage, $name), [IO.Path]::Combine($root, $name), [IO.Path]::Combine($package, $name))
        }
        [Diagnostics.Process]::Start($exe) | Out-Null
    } finally {
        Add-Type -AssemblyName System.Windows.Forms
        [Windows.Forms.MessageBox]::Show($env:KROIVO_ERROR, 'Kroivo') | Out-Null
    }
    exit 1
}
[IO.Directory]::Delete($stage, $true)
