; Instalador de Windows (Inno Setup 6).
; Se compila en GitHub Actions con:
;   ISCC.exe /DAppVersion=2.0.0 packaging\windows\installer.iss
; Las rutas son relativas a esta carpeta.

#ifndef AppVersion
  #define AppVersion "3.1.0"
#endif

[Setup]
AppId={{7E1F3C52-9B4A-4D8E-A6B1-2C5D9F0E8A31}
AppName=Super QR
AppVersion={#AppVersion}
AppVerName=Super QR {#AppVersion}
AppPublisher=TheXian10
AppPublisherURL=https://github.com/TheXian10/SuperQR
AppSupportURL=https://github.com/TheXian10/SuperQR/issues
DefaultDirName={autopf}\Super QR
DefaultGroupName=Super QR
DisableProgramGroupPage=yes
; Se instala sin pedir permisos de administrador (para el usuario actual);
; el instalador ofrece instalar para todos si se prefiere.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\..\dist
OutputBaseFilename=SuperQR-{#AppVersion}-Windows-Instalador
SetupIconFile=..\icons\icon.ico
LicenseFile=..\..\LICENSE
AppCopyright=Copyright (c) 2026 TheXian10
UninstallDisplayIcon={app}\icon.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\target\release\super-qr.exe"; DestDir: "{app}"; DestName: "SuperQR.exe"; Flags: ignoreversion
Source: "..\icons\icon.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\THIRD-PARTY.md"; DestDir: "{app}"; DestName: "THIRD-PARTY.txt"; Flags: ignoreversion

[InstallDelete]
; El programa se llamaba QRCreator.exe antes de la versión 3.0.
Type: files; Name: "{app}\QRCreator.exe"
Type: files; Name: "{autoprograms}\QR Creator.lnk"
Type: files; Name: "{autodesktop}\QR Creator.lnk"

[Icons]
Name: "{autoprograms}\Super QR"; Filename: "{app}\SuperQR.exe"; IconFilename: "{app}\icon.ico"
Name: "{autodesktop}\Super QR"; Filename: "{app}\SuperQR.exe"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\SuperQR.exe"; Description: "{cm:LaunchProgram,Super QR}"; Flags: nowait postinstall skipifsilent
