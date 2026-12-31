#Requires -Version 5.1
# End-to-end installation check on a fresh, disposable GitHub-hosted Windows runner.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') {
    throw 'Run the installer smoke test on a disposable GitHub-hosted Windows runner.'
}

$installRoot = Join-Path $env:LOCALAPPDATA 'Programs'
$stableDir = Join-Path $installRoot 'Console Mode'
$alphaDir = Join-Path $installRoot 'Console Mode 2 Alpha'
$stableData = Join-Path $env:LOCALAPPDATA 'ConsoleMode'
$alphaData = Join-Path $env:LOCALAPPDATA 'ConsoleMode2'
$uninstallKeys = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
$stableEntry = Join-Path $uninstallKeys '{6C1C3E8B-4F0E-4E0B-9C62-3A7E1D0C5B21}_is1'
$alphaEntry = Join-Path $uninstallKeys '{388223BE-BE29-42B4-AC17-4394D1A5F7FF}_is1'
foreach ($path in $stableDir, $alphaDir, $stableData, $alphaData, $stableEntry, $alphaEntry) {
    if (Test-Path -LiteralPath $path) { throw "Expected a clean runner. Found $path" }
}

function Invoke-Setup($path, $arguments) {
    $process = Start-Process -FilePath $path -ArgumentList $arguments -WindowStyle Hidden -PassThru
    if (-not $process.WaitForExit(120000)) { throw "Setup timed out: $path" }
    if ($process.ExitCode -ne 0) { throw "Setup failed ($($process.ExitCode)): $path" }
}

function Stop-TestInstance($path) {
    Get-Process -Name ([IO.Path]::GetFileNameWithoutExtension($path)) -ErrorAction SilentlyContinue |
        Where-Object Path -eq $path | Stop-Process -Force
}

function Get-StableState {
    $runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    $protocolKey = 'HKCU:\Software\Classes\consolemode\shell\open\command'
    $shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Console Mode.lnk'
    $stableConfig = Join-Path $stableData 'config.json'
    [ordered]@{
        exe = (Get-FileHash -LiteralPath $stableExe).Hash
        shortcut = (Get-FileHash -LiteralPath $shortcut).Hash
        version = (Get-ItemProperty -LiteralPath $stableEntry).DisplayVersion
        language = (Get-ItemProperty -LiteralPath 'HKCU:\Software\ConsoleMode').Language
        startup = (Get-ItemProperty -LiteralPath $runKey -Name ConsoleMode).ConsoleMode
        protocol = (Get-Item -LiteralPath $protocolKey).GetValue('')
        data = (Get-FileHash -LiteralPath $marker).Hash
        config = if (Test-Path -LiteralPath $stableConfig) { (Get-FileHash -LiteralPath $stableConfig).Hash }
    } | ConvertTo-Json -Compress
}

$dist = Join-Path $PSScriptRoot '..\dist\v2'
$installer = Join-Path $dist 'ConsoleMode2Alpha-Setup-x64.exe'
$expected = ((Get-Content -LiteralPath "$installer.sha256" -Raw).Trim() -split '\s+')[0]
if ((Get-FileHash -LiteralPath $installer).Hash -ne $expected) { throw 'Alpha checksum mismatch' }
$stableInstaller = Join-Path $env:RUNNER_TEMP 'ConsoleMode-1.7.1-Setup-x64.exe'
Invoke-WebRequest -UseBasicParsing -Uri 'https://github.com/lippdev/consolemode/releases/download/v1.7.1/ConsoleMode-Setup-x64.exe' -OutFile $stableInstaller
if ((Get-FileHash -LiteralPath $stableInstaller).Hash -ne 'e814378cb9d672a61237e2ecd9532fbdc450f03335d9f6a8e643510b3fa333de') {
    throw 'Unexpected stable installer digest'
}
$silent = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')
Invoke-Setup $stableInstaller ($silent + '/TASKS=startup,oneclick')
$stableExe = Join-Path $stableDir 'ConsoleMode.exe'
Stop-TestInstance $stableExe
$null = New-Item -Path $stableData -ItemType Directory -Force
$marker = Join-Path $stableData 'ci-preserve.txt'
Set-Content -LiteralPath $marker -Value 'Stable profile'
$stableConfig = Join-Path $stableData 'config.json'
Set-Content -LiteralPath $stableConfig -Encoding ASCII -Value '{"appLanguage":"de-DE","lastRunVersion":"1.7.1","tourDone":true}'
$before = Get-StableState
$old = Join-Path $env:GITHUB_WORKSPACE 'archived-alpha2\dist\v2\ConsoleMode2Alpha-Setup-x64.exe'
if ((Get-FileHash $old).Hash -ne ((Get-Content "$old.sha256" -Raw) -split '\s+')[0]) { throw 'Alpha 2 checksum mismatch' }
Invoke-Setup $old $silent
Start-Sleep -Seconds 3
Stop-TestInstance (Join-Path $alphaDir 'ConsoleMode2.exe')
$null = New-Item -Path $alphaData -ItemType Directory -Force
$profile = Join-Path $alphaData 'config.json'
Set-Content -LiteralPath $profile -Encoding ASCII -Value '{"appLanguage":"es-ES","lastRunVersion":"2.0.0-alpha.2","tourDone":true}'
$log = Join-Path $alphaData 'consolemode2.log'
if (Test-Path $log) { Clear-Content -LiteralPath $log }

Invoke-Setup $installer $silent
$alphaExe = Join-Path $alphaDir 'ConsoleMode2.exe'
foreach ($name in 'ConsoleMode2.exe','ConsoleMode2Home.exe','AppxManifest.xml','ConsoleMode2Home.Dev.sccd') {
    if ((Get-FileHash (Join-Path $alphaDir $name)).Hash -ne (Get-FileHash (Join-Path $dist $name)).Hash) {
        throw "Installed payload mismatch: $name"
    }
}
if (-not (Test-Path -LiteralPath $alphaEntry)) { throw 'Alpha uninstall entry missing' }
# Silent updates auto-launch the app. A fresh profile must reach the GPUI window.
$log = Join-Path $alphaData 'consolemode2.log'
$deadline = (Get-Date).AddSeconds(45)
while (-not ((Test-Path -LiteralPath $log) -and (Select-String -LiteralPath $log -Pattern 'window opened at' -Quiet))) {
    if ((Get-Date) -gt $deadline) { throw 'Installed alpha did not open its window' }
    Start-Sleep -Milliseconds 500
}
if ((Get-StableState) -ne $before) { throw 'Installing or launching the alpha changed stable 1.7.1' }
Start-Sleep -Seconds 3
if ((Get-Content $profile -Raw | ConvertFrom-Json).appLanguage -ne 'es-ES') { throw 'Alpha profile lost' }
Stop-TestInstance $alphaExe
Invoke-Setup (Join-Path $alphaDir 'unins000.exe') $silent
if ((Test-Path -LiteralPath $alphaExe) -or (Test-Path -LiteralPath $alphaEntry)) { throw 'Alpha uninstall incomplete' }
if ((Get-StableState) -ne $before) { throw 'Uninstalling the alpha changed stable 1.7.1' }

# Reproduce the installed 1.7.1 updater on a PC with no 2.x profile.
Move-Item -LiteralPath $profile -Destination (Join-Path $alphaData 'alpha-profile.json')
Clear-Content -LiteralPath $log
$primary = Join-Path $dist 'ConsoleMode-Setup-x64.exe'
if ((Get-FileHash $primary).Hash -ne ((Get-Content "$primary.sha256" -Raw) -split '\s+')[0]) { throw 'Primary checksum mismatch' }
Invoke-Setup $primary @('/SILENT','/SUPPRESSMSGBOXES','/NORESTART','/CLOSEAPPLICATIONS')
$deadline = (Get-Date).AddSeconds(45)
while (-not (Select-String -LiteralPath $log -Pattern 'window opened at' -Quiet)) {
    if ((Get-Date) -gt $deadline) { throw 'Beta failed to open after replacing 1.7.1' }
    Start-Sleep -Milliseconds 500
}
$installed = Get-ItemProperty -LiteralPath $stableEntry
$version = $installed.DisplayVersion
$expectedProduct = if ($version.Contains('-')) { 'Console Mode 2.0 Beta' } else { 'Console Mode' }
if ($installed.DisplayName -ne $expectedProduct -or (Get-Item -LiteralPath $stableExe).VersionInfo.ProductName -ne $expectedProduct) {
    throw "Unexpected product identity for $version"
}
# A migrated profile sees the one-time invitation first. Interrupt it and
# relaunch to verify the update notice was neither lost nor blocked by it.
while (!(Test-Path $profile) -or (Get-Content $profile -Raw | ConvertFrom-Json).supportInviteShown -ne $true) {
    if ((Get-Date) -gt $deadline) { throw 'First support invitation timed out after migration' }
    Start-Sleep -Milliseconds 500
}
if ((Get-Content $profile -Raw | ConvertFrom-Json).lastRunVersion -eq $version) {
    throw 'Update notice was consumed before the invitation was dismissed'
}
$app = Get-Process -Name ConsoleMode | Where-Object Path -eq $stableExe
if (@($app).Count -ne 1) { throw 'Expected one running primary installation' }
$app.Kill()
if (!$app.WaitForExit(10000)) { throw 'Could not interrupt the first run' }
Start-Process -FilePath $stableExe -ArgumentList '--show'
$deadline = (Get-Date).AddSeconds(45)
while (!(Test-Path $profile) -or (Get-Content $profile -Raw | ConvertFrom-Json).lastRunVersion -ne $version) {
    if ((Get-Date) -gt $deadline) { throw 'Beta welcome timed out' }
    Start-Sleep -Milliseconds 500
}
if ((Get-FileHash $stableExe).Hash -ne (Get-FileHash (Join-Path $dist 'ConsoleMode2.exe')).Hash) { throw 'Old executable was not replaced' }
if (Test-Path $alphaEntry) { throw 'Unexpected second installation' }
$previous = $before | ConvertFrom-Json
$current = Get-StableState | ConvertFrom-Json
foreach ($key in 'startup','protocol','data','config') {
    if ($current.$key -ne $previous.$key) { throw "Lost 1.x setting: $key" }
}
$links = New-Object -ComObject WScript.Shell
foreach ($link in 'Programs\Console Mode.lnk','Desktop\Console Mode 1 Click.lnk') {
    $folder, $name = $link.Split('\')
    $path = Join-Path ([Environment]::GetFolderPath($folder)) $name
    if ($links.CreateShortcut($path).TargetPath -ne $stableExe) { throw "Broken shortcut: $name" }
}
$import = Get-Content $profile -Raw | ConvertFrom-Json
if ($import.appLanguage -ne 'de-DE' -or $import.importedFrom -ne '1.7' -or !$import.startWithWindows) { throw 'Profile migration failed' }
if ($current.version -ne $import.lastRunVersion) { throw 'Update notice not recorded' }
if ($import.supportInviteShown -ne $true) { throw 'Invitation state lost after relaunch' }
if ($import.trayAfterSession -ne $false -or $import.confirmEverySession -ne $false -or $import.showItemArt -ne $true) {
    throw 'New 2.0 preferences unexpectedly changed migration defaults'
}
Stop-TestInstance $stableExe

# Repeat Setup with a pre-existing 2.x profile, deliberately different from the 1.7.1 copy.
# This checks profile precedence and registration on the disposable runner, not the live GitHub feed.
Set-Content -LiteralPath $profile -Encoding ASCII -Value '{"appLanguage":"fr-FR","fullscreenMode":"playnite","trayAfterSession":true,"checkUpdates":false,"tourDone":true,"supportInviteShown":true,"lastRunVersion":"2.0.0-beta.3","unknownCiSetting":123}'
Clear-Content -LiteralPath $log
Invoke-Setup $primary @('/SILENT','/SUPPRESSMSGBOXES','/NORESTART','/CLOSEAPPLICATIONS')
$deadline = (Get-Date).AddSeconds(45)
do {
    Start-Sleep -Milliseconds 500
    if ((Get-Date) -gt $deadline) { throw 'Existing 2.x profile did not reopen after update' }
    $existing = Get-Content -LiteralPath $profile -Raw | ConvertFrom-Json
} while ($existing.lastRunVersion -ne $version -or !(Select-String -LiteralPath $log -Pattern 'window opened at' -Quiet))
if ($existing.appLanguage -ne 'fr-FR' -or $existing.fullscreenMode -ne 'playnite' -or
    $existing.trayAfterSession -ne $true -or $existing.checkUpdates -ne $false -or $existing.unknownCiSetting -ne 123) {
    throw 'Existing 2.x preferences were reset or overwritten by 1.x'
}
if (Test-Path -LiteralPath $alphaEntry) { throw 'Second installation appeared after the 2.x update' }
Stop-TestInstance $stableExe
Invoke-Setup (Join-Path $stableDir 'unins000.exe') $silent
if ((Test-Path $stableExe) -or (Test-Path $stableEntry)) { throw 'Beta uninstall incomplete' }
if ((Get-FileHash $stableConfig).Hash -ne $previous.config) { throw '1.x data lost on uninstall' }
