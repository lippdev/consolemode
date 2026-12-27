#Requires -Version 5.1
# Run immediately after Test-ConsoleMode2Installer.ps1 in the SAME disposable job.
# The only download is the pinned Beta 4. Neither rehearsal version is published.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or
    $env:RUNNER_OS -ne 'Windows' -or $env:ImageOS -ne 'win22' -or
    $PSVersionTable.PSEdition -ne 'Desktop' -or $PSVersionTable.PSVersion.Major -ne 5) {
    throw 'Requires GitHub-hosted windows-2022 and Windows PowerShell 5.1.'
}
$root = Split-Path -Parent $PSScriptRoot
if ($root -ne $env:GITHUB_WORKSPACE -or $env:CM2_DATA_DIR -or
    (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').CurrentBuildNumber -ne '20348') {
    throw 'The Windows image, repository or profile location is unexpected.'
}
$env:CM2_NO_UPDATE_CHECK = '1'
$env:CM2_NO_OPEN = '1'
$scratch = Join-Path $env:RUNNER_TEMP ('cm-transition-' + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $scratch
$utf8 = [Text.UTF8Encoding]::new($false)
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\Console Mode'
$exe = Join-Path $installDir 'ConsoleMode.exe'
$data = Join-Path $env:LOCALAPPDATA 'ConsoleMode2'
$configPath = Join-Path $data 'config.json'
$log = Join-Path $data 'consolemode2.log'
$uninstall = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
$primary = Join-Path $uninstall '{6C1C3E8B-4F0E-4E0B-9C62-3A7E1D0C5B21}_is1'
$parallel = Join-Path $uninstall '{388223BE-BE29-42B4-AC17-4394D1A5F7FF}_is1'
$startupKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$startup = '"{0}" --tray' -f $exe
$protocol = 'HKCU:\Software\Classes\consolemode\shell\open\command'
$menu = Join-Path ([Environment]::GetFolderPath('Programs')) 'Console Mode.lnk'
$oneClick = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Console Mode 1 Click.lnk'
$links = New-Object -ComObject WScript.Shell

function Invoke-TransitionSetup([string]$Path, [switch]$Remove) {
    $arguments = @('/SILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CLOSEAPPLICATIONS')
    if ($Remove) { $arguments = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') }
    $process = Start-Process -FilePath $Path -ArgumentList $arguments -WindowStyle Hidden -PassThru
    if (!$process.WaitForExit(180000)) { throw "Setup timed out at $Path" }
    if ($process.ExitCode -ne 0) { throw "Setup failed with exit $($process.ExitCode) at $Path" }
}

function Stop-TransitionApp {
    Get-Process -Name ConsoleMode -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } |
        ForEach-Object {
            Stop-Process -InputObject $_ -Force
            if (!$_.WaitForExit(15000)) { throw 'The installed app did not stop.' }
        }
}

function Read-TransitionProfile {
    [IO.File]::ReadAllText($configPath) | ConvertFrom-Json
}

function Assert-TransitionState([string]$Version, [string]$Previous, [string]$Installer, [string]$Stage) {
    $product = if ($Version.Contains('-')) { 'Console Mode 2.0 Beta' } else { 'Console Mode' }
    $setupInfo = [Diagnostics.FileVersionInfo]::GetVersionInfo($Installer)
    # Inno Setup uses padded string resources in its setup loader.
    if (([string]$setupInfo.ProductName).TrimEnd() -ne $product) {
        throw "Setup product mismatch for $Version. Expected '$product', read '$($setupInfo.ProductName)' ($($setupInfo.FileDescription))."
    }
    Clear-Content -LiteralPath $log
    Invoke-TransitionSetup $Installer
    $deadline = (Get-Date).AddSeconds(60)
    while ($true) {
        Start-Sleep -Milliseconds 400
        if ((Get-Date) -gt $deadline) {
            Get-Content -LiteralPath $log -Tail 30 -Encoding UTF8 | Write-Host
            throw "Expected the installed $Version to open and record its update notice."
        }
        try {
            $lines = [IO.File]::ReadAllText($log)
            if ($lines.Contains("$product $Version aberto") -and $lines.Contains('window opened at') -and
                $lines.Contains("(antes $Previous)") -and (Read-TransitionProfile).lastRunVersion -eq $Version) {
                break
            }
        }
        catch [IO.IOException] { continue } # Rust may be appending to the startup log.
    }

    $entry = Get-ItemProperty -LiteralPath $primary
    $info = (Get-Item -LiteralPath $exe).VersionInfo
    if ($entry.DisplayName -ne $product -or $entry.DisplayVersion -ne $Version -or
        $entry.InstallLocation.TrimEnd('\') -ne $installDir -or $info.ProductName -ne $product -or
        $info.FileDescription -ne $product -or (Test-Path -LiteralPath $parallel)) {
        throw "Unexpected installation identity for $Version"
    }
    if (@(Get-Process -Name ConsoleMode | Where-Object { $_.Path -eq $exe }).Count -ne 1) {
        throw "Expected one running primary installation for $Version"
    }
    Stop-TransitionApp
    if ($Stage) {
        foreach ($file in 'ConsoleMode2.exe', 'ConsoleMode2Home.exe', 'AppxManifest.xml', 'ConsoleMode2Home.Dev.sccd') {
            $installed = if ($file -eq 'ConsoleMode2.exe') { $exe } else { Join-Path $installDir $file }
            if ((Get-FileHash -LiteralPath $installed).Hash -ne (Get-FileHash -LiteralPath (Join-Path $Stage $file)).Hash) {
                throw "Installed file differs from staged $Version payload ($file)"
            }
        }
    }
    if ((Get-ItemProperty -LiteralPath $startupKey -Name ConsoleMode).ConsoleMode -ne $startup -or
        (Get-Item -LiteralPath $protocol).GetValue('') -ne ('"{0}" "%1"' -f $exe)) {
        throw "Startup or consolemode URI registration changed on $Version"
    }
    foreach ($path in $menu, $oneClick) {
        if (!(Test-Path -LiteralPath $path) -or $links.CreateShortcut($path).TargetPath -ne $exe) {
            throw "Shortcut lost its target at $path"
        }
    }
    if ($links.CreateShortcut($oneClick).Arguments -ne '--start') { throw 'One-click shortcut arguments lost.' }
    $config = Read-TransitionProfile
    if ($config.appLanguage -ne 'fr-FR' -or $config.fullscreenMode -ne 'playnite' -or
        $config.checkUpdates -ne $false -or !$config.startWithWindows -or !$config.tourDone -or
        $config.controllerLayout -ne 'playstation' -or $config.unknownCiSetting -ne 123 -or
        $config.gameProfiles.Count -ne 1 -or $config.gameProfiles[0].steamAppId -ne 42 -or
        $config.gameProfiles[0].fpsLimit -ne 90 -or $config.gameProfiles[0].futureField -ne 'preserved') {
        throw "Lost preferences, game profile or unrecognized fields on $Version"
    }
    foreach ($file in $protected.Keys) {
        if ((Get-FileHash -LiteralPath $file).Hash -ne $protected[$file]) { throw "Changed protected file $file" }
    }
    Write-Host "OK $Previous -> $Version ($product). Installed app opened with its existing profile."
}

function Invoke-TransitionTests([string[]]$CargoArgs) {
    # Windows PowerShell treats cargo progress on stderr as an error when redirected.
    $ErrorActionPreference = 'Continue'
    & cargo @CargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo $CargoArgs failed" }
}

# Keep the release payload and the earlier migration fixtures byte-for-byte intact.
foreach ($path in $primary, $parallel, $exe) {
    if (Test-Path -LiteralPath $path) { throw "Previous uninstall incomplete at $path" }
}
$protected = @{}
foreach ($file in @(
    (Join-Path $env:LOCALAPPDATA 'ConsoleMode\config.json'),
    (Join-Path $env:LOCALAPPDATA 'ConsoleMode\ci-preserve.txt'),
    (Join-Path $data 'alpha-profile.json'),
    (Join-Path $root 'dist\v2\ConsoleMode-Setup-x64.exe'),
    (Join-Path $root 'dist\v2\ConsoleMode-Setup-x64.exe.sha256')
)) { $protected[$file] = (Get-FileHash -LiteralPath $file).Hash }
$seed = Read-TransitionProfile
if ($seed.unknownCiSetting -ne 123 -or $seed.appLanguage -ne 'fr-FR') { throw 'Previous installer test fixture missing.' }
$published = Join-Path $scratch 'Beta4-Setup-x64.exe'
Invoke-WebRequest -UseBasicParsing -TimeoutSec 180 -OutFile $published -Uri 'https://github.com/lippdev/consolemode/releases/download/v2.0.0-beta.4/ConsoleMode-Setup-x64.exe'
if ((Get-FileHash -LiteralPath $published -Algorithm SHA256).Hash -ne '029d04f248007a724e8262f143841fe9f5ccb9be0db52b161c62164923a02c1f') {
    throw 'Unexpected published Beta 4 installer digest.'
}

# Seed the earlier profile without preferences which did not exist in the published app.
$seed.lastRunVersion = '2.0.0-beta.3'
$seed.introAnimation = $false
$seed.controllerLayout = 'playstation'
$seed.gameProfiles = @([ordered]@{ steamAppId = 42; name = 'Test Game'; fpsLimit = 90; futureField = 'preserved' })
foreach ($field in 'trayAfterSession', 'confirmEverySession', 'showItemArt') { $seed.PSObject.Properties.Remove($field) }
[IO.File]::WriteAllText($configPath, ($seed | ConvertTo-Json -Depth 32), $utf8)
if (!(Test-Path -LiteralPath $startupKey)) { $null = New-Item -Path $startupKey -Force }
$null = New-ItemProperty -LiteralPath $startupKey -Name ConsoleMode -PropertyType String -Value $startup -Force
$shortcut = $links.CreateShortcut($oneClick)
$shortcut.TargetPath = $exe
$shortcut.Arguments = '--start'
$shortcut.Save()

$manifest = Join-Path $root 'Cargo.toml'
$lock = Join-Path $root 'Cargo.lock'
$manifestBytes = [IO.File]::ReadAllBytes($manifest)
$lockBytes = [IO.File]::ReadAllBytes($lock)
$sourceToml = $utf8.GetString($manifestBytes)
$sourceLock = $utf8.GetString($lockBytes)
$package = [regex]::Match($sourceToml, '(?m)^\[workspace\.package\]\r?\nversion = "([^"]+)"')
if (!$package.Success) { throw 'Cannot locate the workspace version.' }
$versionField = $package.Groups[1]
$crateVersions = [regex]('(?m)(^\[\[package\]\]\r?\nname = "cm-[a-z0-9-]+"\r?\nversion = ")' + [regex]::Escape($versionField.Value) + '"')
if (!$crateVersions.IsMatch($sourceLock)) { throw 'No matching cm-* workspace package versions in Cargo.lock.' }

Push-Location $root
try {
    $previous = '2.0.0-beta.4'
    Assert-TransitionState $previous '2.0.0-beta.3' $published ''
    $oldHash = (Get-FileHash -LiteralPath $exe).Hash
    foreach ($version in '2.0.0-beta.5', '2.0.0') {
        $stage = Join-Path $scratch $version
        $toml = $sourceToml.Remove($versionField.Index, $versionField.Length).Insert($versionField.Index, $version)
        [IO.File]::WriteAllText($manifest, $toml, $utf8)
        [IO.File]::WriteAllText($lock, $crateVersions.Replace($sourceLock, '${1}' + $version + '"'), $utf8)
        Invoke-TransitionTests @('test', '--release', '--locked', '-p', 'cm-core')
        if ($version -eq '2.0.0') {
            Invoke-TransitionTests @('test', '--release', '--locked', '-p', 'cm-app', '--bin', 'ConsoleMode2')
        }
        & (Join-Path $PSScriptRoot 'Publish-ConsoleMode2.ps1') -Target Installer -PrimaryOnly -OutputDirectory $stage
        $setup = Join-Path $stage 'ConsoleMode-Setup-x64.exe'
        $expected = (Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash + '  ConsoleMode-Setup-x64.exe'
        if ([IO.File]::ReadAllText("$setup.sha256").Trim() -ne $expected -or
            (Test-Path -LiteralPath (Join-Path $stage 'ConsoleMode2Alpha-Setup-x64.exe'))) {
            throw "Unexpected installer or checksum in $stage"
        }
        Assert-TransitionState $version $previous $setup $stage
        $hash = (Get-FileHash -LiteralPath $exe).Hash
        if ($hash -eq $oldHash) { throw "The installer did not replace the $previous executable." }
        $oldHash = $hash
        $previous = $version
        $config = Read-TransitionProfile
        $stable = $version -eq '2.0.0'
        if ($config.trayAfterSession -ne $stable -or $config.confirmEverySession -ne $stable -or
            $config.showItemArt -ne (!$stable)) { throw "Unexpected 2.x preferences on $version" }
        if (!$stable) {
            # Change all three newly introduced preferences before upgrading to stable.
            $config.trayAfterSession = $true
            $config.confirmEverySession = $true
            $config.showItemArt = $false
            [IO.File]::WriteAllText($configPath, ($config | ConvertTo-Json -Depth 32), $utf8)
        }
    }
    # A normal second start must read its own profile without repeating the notice.
    Clear-Content -LiteralPath $log
    $again = Start-Process -FilePath $exe -ArgumentList '--show', '--quit-after', '3' -WindowStyle Hidden -PassThru
    if (!$again.WaitForExit(45000) -or $again.ExitCode -ne 0) { throw 'Stable relaunch did not exit cleanly.' }
    $lines = [IO.File]::ReadAllText($log)
    if (!$lines.Contains('window opened at') -or !$lines.Contains('config: Own') -or $lines.Contains('novidades:') -or
        (Read-TransitionProfile).lastRunVersion -ne '2.0.0') { throw 'Stable repeated the update notice or lost its profile.' }
    $protected[$configPath] = (Get-FileHash -LiteralPath $configPath).Hash
    Invoke-TransitionSetup (Join-Path $installDir 'unins000.exe') -Remove
    foreach ($path in $exe, $primary, $parallel, $menu, $protocol) {
        if (Test-Path -LiteralPath $path) { throw "Stable uninstall incomplete at $path" }
    }
    if ((Get-ItemProperty -LiteralPath $startupKey -Name ConsoleMode -ErrorAction SilentlyContinue).ConsoleMode) {
        throw 'Stable uninstall left a startup entry.'
    }
    foreach ($file in $protected.Keys) {
        if ((Get-FileHash -LiteralPath $file).Hash -ne $protected[$file]) { throw "Uninstall changed $file" }
    }
}
finally {
    [IO.File]::WriteAllBytes($manifest, $manifestBytes)
    [IO.File]::WriteAllBytes($lock, $lockBytes)
    Pop-Location
    Stop-TransitionApp
}
Write-Host 'OK. Published Beta 4 -> rehearsal Beta 5 -> rehearsal stable 2.0.0 -> uninstall.'
