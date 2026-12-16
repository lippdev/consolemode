; Primary updates 1.x in place. /DAlphaUpgrade preserves the separate preview installation.
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef NumericVersion
  #define NumericVersion "0.0.0.0"
#endif
#ifndef SourceDir
  #error SourceDir (the folder staged by Publish-ConsoleMode2.ps1) is required
#endif
#ifndef OutputDir
  #define OutputDir "..\dist\v2"
#endif
#ifndef Arch
  #define Arch "x64"
#endif

#define AppName "Console Mode 2.0 Beta"
#ifdef AlphaUpgrade
  #define AppExe "ConsoleMode2.exe"
  #define RunName "ConsoleMode2Alpha"
  #define SetupName "ConsoleMode2Alpha-Setup-"
  #define InstallName "Console Mode 2.0 Beta"
#else
  #define AppExe "ConsoleMode.exe"
  #define RunName "ConsoleMode"
  #define SetupName "ConsoleMode-Setup-"
  #define InstallName "Console Mode"
#endif

[Setup]
#ifdef AlphaUpgrade
AppId={{388223BE-BE29-42B4-AC17-4394D1A5F7FF}
#else
AppId={{6C1C3E8B-4F0E-4E0B-9C62-3A7E1D0C5B21}
#endif
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=lippdev
AppPublisherURL=https://github.com/lippdev/consolemode
AppSupportURL=https://github.com/lippdev/consolemode/issues
AppUpdatesURL=https://github.com/lippdev/consolemode/releases
VersionInfoVersion={#NumericVersion}
VersionInfoProductName={#AppName}
VersionInfoDescription={#AppName} Setup
DefaultDirName={localappdata}\Programs\{#InstallName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename={#SetupName}{#Arch}
SetupIconFile=..\crates\cm-app\assets\ConsoleMode2.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
LicenseFile=..\LICENSE
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
; Always ask for the installer language, preselecting the Windows display language.
; Silent in-app updates skip the dialog and reuse the language of the previous install.
ShowLanguageDialog=yes
LanguageDetectionMethod=uilanguage
UsePreviousLanguage=yes
; Updates run silently from inside the app; close it through Restart Manager if it is still up.
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
ptbr.LaunchApp=Abrir o Console Mode 2.0 Beta
en.LaunchApp=Open Console Mode 2.0 Beta
es.LaunchApp=Abrir Console Mode 2.0 Beta
de.LaunchApp=Console Mode 2.0 Beta öffnen
fr.LaunchApp=Ouvrir Console Mode 2.0 Beta
ru.LaunchApp=Открыть Console Mode 2.0 Beta
ptbr.RemoveHomeFirst=Remova primeiro o registro da Home do Modo Xbox em Ajustes do Console Mode 2.0 Beta.
en.RemoveHomeFirst=Remove the Xbox Mode Home registration in Console Mode 2.0 Beta Settings before uninstalling.
es.RemoveHomeFirst=Elimina el registro de la pantalla de inicio del modo Xbox en los ajustes de Console Mode 2.0 Beta antes de desinstalar.
de.RemoveHomeFirst=Entferne vor der Deinstallation die Registrierung als Xbox-Modus-Start-App in den Einstellungen von Console Mode 2.0 Beta.
fr.RemoveHomeFirst=Supprimez l’inscription de l’application d’accueil du mode Xbox dans les paramètres de Console Mode 2.0 Beta avant de désinstaller.
ru.RemoveHomeFirst=Перед удалением отключите регистрацию домашнего приложения режима Xbox в настройках Console Mode 2.0 Beta.

[Files]
Source: "{#SourceDir}\ConsoleMode2.exe"; DestName: "{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\ConsoleMode2Home.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\AppxManifest.xml"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\ConsoleMode2Home.Dev.sccd"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\FseAssets\*.png"; DestDir: "{app}\FseAssets"; Flags: ignoreversion
Source: "..\docs\v2\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; DestName: "THIRD_PARTY_NOTICES.md"; Flags: ignoreversion
Source: "..\crates\cm-ui\assets\fonts\SourceSans3-OFL.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\crates\cm-ui\assets\fonts\PlusJakartaSans-OFL.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

#ifdef AlphaUpgrade
[InstallDelete]
Type: files; Name: "{autoprograms}\Console Mode 2 Alpha.lnk"
#else
[Registry]
Root: HKCU; Subkey: "Software\Classes\consolemode"; ValueType: string; ValueData: "URL:Console Mode"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\consolemode"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\consolemode\DefaultIcon"; ValueType: string; ValueData: """{app}\{#AppExe}"",0"
Root: HKCU; Subkey: "Software\Classes\consolemode\shell\open\command"; ValueType: string; ValueData: """{app}\{#AppExe}"" ""%1"""
#endif
[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "{#RunName}"; Flags: uninsdeletevalue

[Icons]
Name: "{autoprograms}\{#InstallName}"; Filename: "{app}\{#AppExe}"

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchApp}"; Flags: nowait postinstall skipifsilent
; In-app updates install with /SILENT: bring the app back afterwards.
Filename: "{app}\{#AppExe}"; Parameters: "--show"; Flags: nowait; Check: WizardSilent

; User data in %LOCALAPPDATA%\ConsoleMode2 (config, screen backup) is kept on uninstall on purpose.

[Code]
function InitializeUninstall(): Boolean;
var
  Exe: String;
  ExitCode: Integer;
begin
  Result := True;
  Exe := ExpandConstant('{app}\{#AppExe}');
  if FileExists(Exe) and Exec(Exe, '--fse-uninstall-check', ExpandConstant('{app}'),
    SW_HIDE, ewWaitUntilTerminated, ExitCode) and (ExitCode = 2) then
  begin
    SuppressibleMsgBox(CustomMessage('RemoveHomeFirst'), mbError, MB_OK, IDOK);
    Result := False;
  end;
end;
