; The Windows installer, for this user only and without administrator rights: iscc /DVersion=1.0.0 packaging\setup.iss
[Setup]
AppId={{6D0C52B4-0E5B-4C57-9B0A-7C1F2F5E6A03}
AppName=Macropad
AppVersion={#Version}
AppPublisher=scenegore
AppPublisherURL=https://github.com/scenegore/macropad
DefaultDirName={autopf}\scenegore Macropad
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\Macropad.exe
OutputDir=..\..\out
OutputBaseFilename=Macropad-setup
WizardStyle=modern
CloseApplications=yes

[Files]
Source: "..\target\release\macropad.exe"; DestDir: "{app}"; DestName: "Macropad.exe"

[Icons]
Name: "{autoprograms}\Macropad"; Filename: "{app}\Macropad.exe"

[Run]
Filename: "{app}\Macropad.exe"; Description: "Start Macropad"; Flags: nowait postinstall skipifsilent
