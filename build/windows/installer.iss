[Setup]
AppId=jakedev2.ProBlox
AppName=XylarBlox
AppVersion={#Version}
AppPublisher=ProBlox
AppSupportURL=https://github.com/jakedev2/ProBlox/issues
DefaultDirName={localappdata}\Programs\ProBlox
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
MinVersion=10.0
DisableProgramGroupPage=yes
UninstallDisplayIcon={app}\bin\XylarBlox.exe
Compression=lzma2
SolidCompression=yes

[Files]
Source: "{#Bundle}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{userprograms}\XylarBlox"; Filename: "{app}\bin\XylarBlox.exe"

[Run]
Filename: "{app}\bin\XylarBlox.exe"; Description: "Open XylarBlox"; Flags: nowait postinstall skipifsilent
