[Setup]
AppId=jakedev2.ProBlox
AppName=ProBlox
AppVersion={#Version}
VersionInfoVersion={#FileVersion}
VersionInfoTextVersion={#Version}
VersionInfoProductName=ProBlox
VersionInfoProductTextVersion={#Version}
AppPublisher=ProBlox
AppSupportURL=https://github.com/jakedev2/ProBlox/issues
DefaultDirName={localappdata}\Programs\ProBlox
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
MinVersion=10.0
DisableProgramGroupPage=yes
SetupIconFile=ProBlox.ico
UninstallDisplayIcon={app}\bin\ProBlox.exe
Compression=lzma2
SolidCompression=yes

[Files]
Source: "{#Bundle}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{userprograms}\ProBlox"; Filename: "{app}\bin\ProBlox.exe"

[Run]
Filename: "{app}\bin\ProBlox.exe"; Description: "Open ProBlox"; Flags: nowait postinstall skipifsilent
