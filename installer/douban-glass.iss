#define MyAppName "豆瓣模板生成器 (Douban Glass)"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "Douban Glass"
#define MyAppExeName "douban-glass.exe"

[Setup]
AppId={{9A7B2E41-5C3D-48B2-9E10-7F2C81D40A6B}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DefaultDirName={autopf}\DoubanGlass
DefaultGroupName=豆瓣模板生成器
AllowNoIcons=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename=DoubanGlass-Setup-{#MyAppVersion}
SetupIconFile=..\assets\douban.ico
UninstallDisplayIcon={app}\douban.ico
Compression=lzma2/normal
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "chinesesimplified"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\douban.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\douban.ico"
Name: "{group}\卸载 {#MyAppName}"; Filename: "{uninstallexe}"; IconFilename: "{app}\douban.ico"
Name: "{autodesktop}\豆瓣模板生成器"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\douban.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
