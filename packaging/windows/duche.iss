#ifndef StageDir
  #error StageDir is required
#endif
#ifndef OutDir
  #error OutDir is required
#endif
[Setup]
AppId=Duche.Nemesis.Windows
AppName=Duche
AppVersion=0.3.0
AppPublisher=Duche
AppPublisherURL=https://github.com/UlyssesLeoLee/Duche
AppSupportURL=https://github.com/UlyssesLeoLee/Duche/issues
DefaultDirName={localappdata}\Programs\Duche
DefaultGroupName=Duche
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutDir}
OutputBaseFilename=Duche-0.3.0-preview.1-Windows-x64-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\Duche.exe
LicenseFile={#StageDir}\LICENSE.txt
DisableProgramGroupPage=yes
CloseApplications=yes
RestartApplications=no

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Duche - Ice Breakout"; Filename: "{app}\Duche.exe"; Parameters: "--ice"; WorkingDir: "{app}"
Name: "{group}\Duche - Ice Duel"; Filename: "{app}\Duche.exe"; Parameters: "--ice --duel"; WorkingDir: "{app}"
Name: "{group}\Duche - Traffic Roguelite"; Filename: "{app}\Duche.exe"; WorkingDir: "{app}"
Name: "{group}\Duche - Local Server"; Filename: "{app}\ice-server.exe"; Parameters: "127.0.0.1:7411"; WorkingDir: "{app}"
Name: "{group}\Duche - Local Online Match"; Filename: "{app}\Duche.exe"; Parameters: "--ice --online=127.0.0.1:7411"; WorkingDir: "{app}"
Name: "{group}\Uninstall Duche"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Duche"; Filename: "{app}\Duche.exe"; Parameters: "--ice"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\Duche.exe"; Parameters: "--ice"; WorkingDir: "{app}"; Description: "Play Duche Ice Breakout"; Flags: nowait postinstall skipifsilent unchecked
