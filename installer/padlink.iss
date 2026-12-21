; Inno Setup 6 installer script for PadLink (Windows x64, zero-Admin per-user install)

#define MyAppName "PadLink"
#define MyAppVersion "0.4.0"
#define MyAppPublisher "DmsLabs"
#define MyAppExeName "PadLink.exe"

[Setup]
AppId={{8E2B4C19-5A3D-4F71-B092-7C1D8E4A6F30}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
DisableReadyPage=yes
DisableWelcomePage=no
WizardStyle=modern
SetupIconFile=..\assets\padlink.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName} (Stream Deck untuk PC Windows)
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
OutputDir=..\dist
OutputBaseFilename=PadLink-Setup-{#MyAppVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Messages]
WelcomeLabel1=Selamat datang di Installer {#MyAppName}
WelcomeLabel2=Installer ini akan memasang {#MyAppName} {#MyAppVersion} (ubah HP Android jadi Stream Deck untuk PC Windows lewat Wi-Fi).%n%nKonfigurasi disimpan rapi di AppData sehingga folder instalasi dan Desktop Anda tetap bersih.
FinishedHeadingLabel=Pemasangan {#MyAppName} selesai
FinishedLabelNoIcons={#MyAppName} siap digunakan. Jalankan dari Start Menu lalu klik 'Hubungkan HP'.
FinishedLabel={#MyAppName} siap digunakan. Jalankan dari Start Menu lalu klik 'Hubungkan HP'.
ButtonInstall=&Install
ButtonFinish=&Selesai
ButtonNext=&Lanjut >
ButtonBack=< &Kembali
ButtonCancel=Batal

[Tasks]
Name: "desktopicon"; Description: "Buat shortcut di Desktop"; GroupDescription: "Shortcut:"; Flags: unchecked
Name: "autostart"; Description: "Jalankan otomatis saat Windows mulai"; GroupDescription: "Startup:"; Flags: unchecked

[Files]
Source: "..\target\release\padlink.exe"; DestDir: "{app}"; DestName: "{#MyAppExeName}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Comment: "Stream Deck untuk PC Windows"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon; Comment: "Stream Deck untuk PC Windows"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#MyAppName}"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Buka {#MyAppName} sekarang"; Flags: nowait postinstall skipifsilent
