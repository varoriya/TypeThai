; Inno Setup script for VaroTypeThai.
; Build with: ISCC.exe packaging\typethai.iss  (Inno Setup 6+)

#define MyAppName "VaroTypeThai"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "varoriya"
#define MyAppURL "https://github.com/varoriya/TypeThai"
#define MyAppExeName "typethai.exe"

[Setup]
AppId={{7B3F2E14-9C6A-4E2B-8D1A-2F5C9A1B3D40}}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
DefaultDirName={localappdata}\Programs\VaroTypeThai
DefaultGroupName=VaroTypeThai
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=VaroTypeThai-Setup-{#MyAppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\LICENSE
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "startup"; Description: "Start VaroTypeThai automatically when Windows starts"; GroupDescription: "Startup:"

[Files]
Source: "..\target\release\typethai.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\VaroTypeThai"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Uninstall VaroTypeThai"; Filename: "{uninstallexe}"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; \
  ValueType: string; ValueName: "VaroTypeThai"; ValueData: """{app}\{#MyAppExeName}"""; \
  Tasks: startup; Flags: uninsdeletevalue

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch VaroTypeThai now"; \
  Flags: nowait postinstall skipifsilent
