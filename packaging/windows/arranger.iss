; Arranger Windows installer (Inno Setup 6). Build with
;   scripts/build-windows-installer.ps1
; which passes AppVersion, SourceDir (staged program files) and OutputDir.
;
; Default is a per-user install without administrator rights:
;   %LOCALAPPDATA%\Programs\Arranger, HKCU file associations, Start menu entry.
; Choosing "install for all users" in the first dialog uses Program Files/HKLM.

#ifndef AppVersion
  #define AppVersion "0.1.2"
#endif
#ifndef SourceDir
  #error SourceDir must point at the staged program files
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

[Setup]
AppId={{6C8E2B57-3F4A-4E8B-9A6D-1F0B7E52A371}
AppName=Arranger
AppVersion={#AppVersion}
AppVerName=Arranger {#AppVersion}
AppPublisher=Arranger
DefaultDirName={autopf}\Arranger
DefaultGroupName=Arranger
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesAssociations=yes
CloseApplications=yes
SetupIconFile=arranger.ico
UninstallDisplayIcon={app}\arranger.ico
UninstallDisplayName=Arranger
LicenseFile={#SourceDir}\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename=Arranger-{#AppVersion}-windows-x64-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "chinesesimplified"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "创建桌面快捷方式"; GroupDescription: "快捷方式："
Name: "cdropenwith"; Description: "在 .cdr 文件的“打开方式”中加入 Arranger（不改变默认程序）"; GroupDescription: "文件关联："; Flags: unchecked

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "arranger.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Arranger"; Filename: "{app}\arranger-desktop.exe"; IconFilename: "{app}\arranger.ico"; Comment: "打开 Arranger"
Name: "{autoprograms}\Arranger 示例文档"; Filename: "{app}\arranger-desktop.exe"; Parameters: """{app}\samples\vector-study.arranger"""; IconFilename: "{app}\arranger.ico"; Check: FileExists(ExpandConstant('{app}\samples\vector-study.arranger'))
Name: "{autodesktop}\Arranger"; Filename: "{app}\arranger-desktop.exe"; IconFilename: "{app}\arranger.ico"; Tasks: desktopicon

[Registry]
; .arranger documents open in Arranger by default. HKA = HKCU for per-user,
; HKLM for all-users installs; everything below is removed on uninstall.
Root: HKA; Subkey: "Software\Classes\.arranger"; ValueType: string; ValueName: ""; ValueData: "Arranger.Document"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.arranger\OpenWithProgids"; ValueType: string; ValueName: "Arranger.Document"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Arranger.Document"; ValueType: string; ValueName: ""; ValueData: "Arranger 文档"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Arranger.Document\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\arranger.ico,0"
Root: HKA; Subkey: "Software\Classes\Arranger.Document\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\arranger-desktop.exe"" ""%1"""
; Optional: offer Arranger for CorelDRAW files without taking over the default.
Root: HKA; Subkey: "Software\Classes\Arranger.CdrDocument"; ValueType: string; ValueName: ""; ValueData: "CorelDRAW 文件（Arranger）"; Flags: uninsdeletekey; Tasks: cdropenwith
Root: HKA; Subkey: "Software\Classes\Arranger.CdrDocument\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\arranger.ico,0"; Tasks: cdropenwith
Root: HKA; Subkey: "Software\Classes\Arranger.CdrDocument\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\arranger-desktop.exe"" ""%1"""; Tasks: cdropenwith
Root: HKA; Subkey: "Software\Classes\.cdr\OpenWithProgids"; ValueType: string; ValueName: "Arranger.CdrDocument"; ValueData: ""; Flags: uninsdeletevalue; Tasks: cdropenwith
; Registered application entry, so Windows lists Arranger under "Open with".
Root: HKA; Subkey: "Software\Classes\Applications\arranger-desktop.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "Arranger"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\arranger-desktop.exe\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\arranger.ico,0"
Root: HKA; Subkey: "Software\Classes\Applications\arranger-desktop.exe\SupportedTypes"; ValueType: string; ValueName: ".arranger"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\Applications\arranger-desktop.exe\SupportedTypes"; ValueType: string; ValueName: ".cdr"; ValueData: ""; Tasks: cdropenwith
Root: HKA; Subkey: "Software\Classes\Applications\arranger-desktop.exe\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\arranger-desktop.exe"" ""%1"""
; Lets scripts and agents find the console program without editing PATH.
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\arranger.exe"; ValueType: string; ValueName: ""; ValueData: "{app}\arranger.exe"; Flags: uninsdeletekey

[Run]
Filename: "{app}\arranger-desktop.exe"; Description: "立即打开 Arranger"; Flags: nowait postinstall skipifsilent
