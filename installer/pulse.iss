; Pulse for PC installer (Inno Setup 6). Built by .github/workflows/windows.yml:
;   iscc /DAppVersion=<version> /DSourceDir=<folder with pulse.exe> installer\pulse.iss
; Installs for the current user (no admin prompt) and adds Pulse to the Start menu.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef SourceDir
  #define SourceDir "..\dist\pulse"
#endif

[Setup]
AppId={{2A5DEF29-3348-4624-A423-D66433CFE687}
AppName=Pulse
AppVersion={#AppVersion}
AppVerName=Pulse {#AppVersion}
AppPublisher=Pulse
DefaultDirName={localappdata}\Programs\Pulse
DefaultGroupName=Pulse
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=Pulse-Setup-{#AppVersion}
SetupIconFile=..\crates\pulse-app\icons\pulse.ico
UninstallDisplayIcon={app}\pulse.exe
UninstallDisplayName=Pulse
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
LicenseFile=..\LICENSE

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Shortcuts:"; Flags: unchecked

[Files]
Source: "{#SourceDir}\pulse.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LEGAL.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Pulse"; Filename: "{app}\pulse.exe"
Name: "{autodesktop}\Pulse"; Filename: "{app}\pulse.exe"; Tasks: desktopicon

[Run]
; also after a quiet install (Pulse's own updates), so Pulse comes back on its own
Filename: "{app}\pulse.exe"; Description: "Open Pulse"; Flags: nowait postinstall
