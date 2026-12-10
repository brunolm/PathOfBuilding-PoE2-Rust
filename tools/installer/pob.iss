; Inno Setup script for the Windows installer of the Rust app. tools/installer/build.ps1
; compiles it from the release folder `cargo xtask dist` assembles.
;
; The install is per user, with no admin prompt: the app updates itself by rewriting its own
; folder (docs/standalone-layout.md, Updates), which needs write access to it.

#ifndef AppVersion
  #error Pass /DAppVersion=<version>
#endif
#ifndef NumericVersion
  #error Pass /DNumericVersion=<major.minor.patch>
#endif
#ifndef SourceDir
  #error Pass /DSourceDir=<release folder>
#endif
#ifndef OutputDir
  #error Pass /DOutputDir=<folder for the setup exe>
#endif

#define AppName "Path of Building PoE2 (Rust)"
#define AppUrl "https://github.com/brunolm/PathOfBuilding-PoE2-Rust"

[Setup]
; Keeps upgrades and the uninstaller tied to one entry; never change it.
AppId={{DE4B1EFE-8413-49E1-86FD-897BCAEE81F9}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=Path of Building Community
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#AppUrl}/releases
VersionInfoVersion={#NumericVersion}
DefaultDirName={userpf}\{#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=PathOfBuilding-PoE2-Setup-{#AppVersion}
SetupIconFile=pob.ico
UninstallDisplayIcon={app}\pob.ico
UninstallDisplayName={#AppName}
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
CloseApplications=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "pob.ico"; DestDir: "{app}"; Flags: ignoreversion
; Makes the app keep settings and builds in Documents\Path of Building (PoE2) rather than
; beside the program (crates/pob-app/src/paths.rs).
Source: "installed.cfg"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\pob.exe"; WorkingDir: "{app}"; IconFilename: "{app}\pob.ico"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\pob.exe"; WorkingDir: "{app}"; IconFilename: "{app}\pob.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\pob.exe"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Updates add files the installer never wrote, which its uninstall log doesn't list.
Type: filesandordirs; Name: "{app}\data"
Type: filesandordirs; Name: "{app}\assets"
