@echo off
setlocal DisableDelayedExpansion
set "KROIVO_DIR=%~dp0"
powershell.exe -NoLogo -NoProfile -Command ^
  "$ErrorActionPreference = 'Stop';" ^
  "Import-Module Microsoft.PowerShell.Utility;" ^
  "$dir = $env:KROIVO_DIR;" ^
  "$m = [IO.File]::ReadAllText([IO.Path]::Combine($dir,'kroivo.json')) | ConvertFrom-Json;" ^
  "$name = [string]$m.name;" ^
  "if (!$name -or $name.IndexOfAny([IO.Path]::GetInvalidFileNameChars()) -ge 0 -or $name -in '.','..' -or $m.count -lt 1 -or $m.count -gt 999999) { throw 'Invalid kroivo.json' };" ^
  "$dest = [IO.Path]::Combine($dir,$name);" ^
  "if ([IO.File]::Exists($dest)) { throw ('File already exists: ' + $dest) };" ^
  "$temp = [IO.Path]::Combine($dir,[IO.Path]::GetRandomFileName());" ^
  "$buffer = New-Object byte[] 4194304;" ^
  "$sha = [Security.Cryptography.SHA256]::Create();" ^
  "$output = [IO.File]::Open($temp,'CreateNew','Write','None');" ^
  "try {" ^
  "  for ($i=1; $i -le $m.count; $i++) {" ^
  "    $part = [IO.Path]::Combine($dir,('part-{0:D6}.bin' -f $i));" ^
  "    Write-Host ('Joining {0} / {1}' -f $i,$m.count);" ^
  "    $source = [IO.File]::OpenRead($part);" ^
  "    try {" ^
  "      while (($n = $source.Read($buffer,0,$buffer.Length)) -gt 0) {" ^
  "        $output.Write($buffer,0,$n);" ^
  "        $null = $sha.TransformBlock($buffer,0,$n,$buffer,0);" ^
  "      }" ^
  "    } finally { $source.Dispose() }" ^
  "  }" ^
  "  $output.Dispose();" ^
  "  $null = $sha.TransformFinalBlock($buffer,0,0);" ^
  "  if ([BitConverter]::ToString($sha.Hash).Replace('-','') -ne $m.sha256) { throw 'SHA-256 mismatch. File damaged.' };" ^
  "  [IO.File]::Move($temp,$dest);" ^
  "  Write-Host ('SHA-256 OK. Done: ' + $dest);" ^
  "} finally { $output.Dispose(); $sha.Dispose(); if ([IO.File]::Exists($temp)) { [IO.File]::Delete($temp) } }"
set "result=%errorlevel%"
pause
exit /b %result%
