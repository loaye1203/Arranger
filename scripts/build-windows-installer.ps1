# Build the Arranger Windows installer (Inno Setup 6) from a portable package.
#
#   ./scripts/build-windows-installer.ps1 -Portable dist/Arranger
#   Extract the public Windows ZIP first. Inno Setup needs ChineseSimplified.isl.
#
# The installer adds a Start menu entry, makes .arranger files open in Arranger
# on double-click (optionally offers it for .cdr), and registers an uninstaller.
# Needs Inno Setup 6 (ISCC.exe). This script does not install it.
param(
    [string]$Portable,
    [string]$Version = '0.1.2',
    [string]$Iscc
)
$ErrorActionPreference = 'Stop'
$taskRoot = Split-Path $PSScriptRoot -Parent
Push-Location $taskRoot
try {
    if (-not $Portable) { $Portable = 'dist/Arranger' }
    $Portable = (Resolve-Path -LiteralPath $Portable).Path
    $taskLauncher = Join-Path $taskRoot 'target/release/arranger-desktop.exe'
    $taskProgram = Join-Path $Portable 'arranger.exe'
    foreach ($taskRequired in @($taskProgram, $taskLauncher, (Join-Path $Portable 'LICENSE'))) {
        if (-not (Test-Path -LiteralPath $taskRequired -PathType Leaf)) { throw "Missing $taskRequired" }
    }
    # Launcher and program must come from the same build.
    $taskBuilt = Join-Path $taskRoot 'target/release/arranger.exe'
    if ((Get-FileHash $taskBuilt).Hash -ne (Get-FileHash $taskProgram).Hash) {
        throw "target/release/arranger.exe differs from $taskProgram; rebuild the portable package from this build."
    }

    if (-not $Iscc) {
        $taskCandidates = @(
            (Get-Command 'ISCC.exe' -ErrorAction SilentlyContinue | ForEach-Object Source),
            (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'),
            (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe'),
            (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe')
        ) | Where-Object { $_ -and (Test-Path -LiteralPath $_) }
        $Iscc = $taskCandidates | Select-Object -First 1
    }
    if (-not $Iscc) { throw 'Inno Setup 6 (ISCC.exe) not found. Install it, or pass -Iscc <path>.' }

    $taskStage = Join-Path $taskRoot "artifacts/windows-installer-stage-$(Get-Date -Format 'yyyyMMdd-HHmmss')"
    New-Item -ItemType Directory -Path $taskStage | Out-Null
    $taskHeadless = Join-Path $Portable 'arranger-headless.exe'
    & python -X utf8 scripts/agent_interface.py $Portable $taskProgram $taskHeadless
    if ($LASTEXITCODE -ne 0) { throw 'Agent interface check failed' }
    Copy-Item -LiteralPath $taskLauncher -Destination $taskStage
    foreach ($taskFile in @('arranger.exe','arranger-headless.exe','LICENSE','NOTICE','README.md','START-ARRANGER.cmd','AGENT_INTERFACE_MANUAL.md','api-v1.schema.json','docs','samples')) {
        Copy-Item -LiteralPath (Join-Path $Portable $taskFile) -Destination $taskStage -Recurse
    }

    $taskOutput = Join-Path $taskRoot 'dist'
    & $Iscc "/DAppVersion=$Version" "/DSourceDir=$taskStage" "/DOutputDir=$taskOutput" (Join-Path $taskRoot 'packaging/windows/arranger.iss')
    if ($LASTEXITCODE -ne 0) { throw 'Inno Setup compilation failed' }
    $taskSetup = Join-Path $taskOutput "Arranger-$Version-windows-x64-setup.exe"
    $taskHash = (Get-FileHash -Algorithm SHA256 $taskSetup).Hash.ToLowerInvariant()
    "$taskHash  $(Split-Path $taskSetup -Leaf)" | Set-Content -LiteralPath "$taskSetup.sha256" -Encoding ASCII
    Write-Output (@{ setup = $taskSetup; sha256 = $taskHash; stage = $taskStage; portable = $Portable } | ConvertTo-Json)
} finally { Pop-Location }
