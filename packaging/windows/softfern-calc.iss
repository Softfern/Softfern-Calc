; Inno Setup script for the Softfern Calc Windows installer.
; Build with: ISCC.exe /DMyAppVersion=0.1.0 packaging\windows\softfern-calc.iss

#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif

#define MyAppName "Softfern Calc"
#define MyAppPublisher "Softfern"
#define MyAppURL "https://github.com/Softfern/Softfern-Calc"
#define MyAppExeName "softfern-calc.exe"

[Setup]
AppId={{8D3E6E2A-7F1C-4B6A-9E0D-2F5B7C1A4D93}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\Softfern Calc
DefaultGroupName=Softfern Calc
DisableProgramGroupPage=yes
OutputDir=..\..\artifacts
OutputBaseFilename=softfern-calc-windows-x86_64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=lowest
LicenseFile=..\..\LICENSE
UninstallDisplayIcon={app}\{#MyAppExeName}
SetupIconFile=..\..\packaging\windows\softfern-calc.ico

[Files]
Source: "..\..\target\x86_64-pc-windows-msvc\release\softfern-calc.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\THIRD_PARTY_LICENSES.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Softfern Calc"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\Softfern Calc"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
