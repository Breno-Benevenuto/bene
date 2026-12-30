; Bene — instalador Windows (Inno Setup 6)
; Compile no Windows com scripts/build-installer.ps1 ou:
;   iscc /DStagingDir=...\staging /DMyAppVersion=0.1.0 bene-setup.iss

#ifndef StagingDir
  #define StagingDir "staging"
#endif

#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif

#define MyAppName "Bene"
#define MyAppPublisher "Breno Benevenuto"
#define MyAppURL "https://github.com/Breno-Benevenuto/bene"
#define MyAppExe "bene.exe"
#define MyServerExe "bened.exe"

[Setup]
AppId={{A7B3C9E1-4F2D-4B8A-9C0E-1D5F6A8B2C3E}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={localappdata}\Programs\Bene
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputBaseFilename=bene-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\{#MyAppExe}
UninstallDisplayName={#MyAppName}
CloseApplications=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Atalho na área de trabalho para iniciar o servidor ({#MyServerExe})"; GroupDescription: "Atalhos:"; Flags: unchecked

[Files]
Source: "{#StagingDir}\{#MyAppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StagingDir}\{#MyServerExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StagingDir}\.tools\*"; DestDir: "{app}\.tools"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\..\docs\profile-snippet-b.txt"; DestDir: "{app}\docs"; Flags: ignoreversion; DestName: "profile-snippet-b.txt"

[Icons]
Name: "{group}\Bene — servidor (bened)"; Filename: "{app}\{#MyServerExe}"
Name: "{group}\Bene — CLI (terminal)"; Filename: "{cmd}"; Parameters: "/K ""{app}\{#MyAppExe}"" --help"
Name: "{group}\Desinstalar {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Bene — servidor"; Filename: "{app}\{#MyServerExe}"; Tasks: desktopicon

[Registry]
; BENE_TOOLS_DIR garante yt-dlp/ffplay mesmo se o CWD não for a pasta de instalação.
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "BENE_TOOLS_DIR"; ValueData: "{app}\.tools"; Flags: uninsdeletevalue

[UninstallDelete]
Type: filesandordirs; Name: "{userappdata}\bene"

[Code]
function NeedsAddPath(Dir: string): Boolean;
var
  OrigPath: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath) then
    OrigPath := '';
  Result := Pos(';' + Dir + ';', ';' + OrigPath + ';') = 0;
end;

procedure AddPath(Dir: string);
var
  OrigPath: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath) then
    OrigPath := '';
  if Pos(';' + Dir + ';', ';' + OrigPath + ';') = 0 then
  begin
    if OrigPath <> '' then
      OrigPath := OrigPath + ';';
    RegWriteStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath + Dir);
  end;
end;

procedure RemovePath(Dir: string);
var
  OrigPath, NewPath: string;
  P: Integer;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath) then
    Exit;
  NewPath := OrigPath;
  P := Pos(';' + Dir, NewPath);
  if P > 0 then
    Delete(NewPath, P, Length(Dir) + 1)
  else if Copy(NewPath, 1, Length(Dir)) = Dir then
    Delete(NewPath, 1, Length(Dir))
  else
    Exit;
  if (Length(NewPath) > 0) and (NewPath[1] = ';') then
    Delete(NewPath, 1, 1);
  RegWriteStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', NewPath);
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  AppDir, FfmpegBin: string;
  PathChanged: Boolean;
begin
  if CurStep = ssPostInstall then
  begin
    AppDir := ExpandConstant('{app}');
    FfmpegBin := AppDir + '\.tools\ffmpeg\bin';
    PathChanged := NeedsAddPath(AppDir) or NeedsAddPath(FfmpegBin);
    AddPath(AppDir);
    AddPath(FfmpegBin);
    if PathChanged then
      MsgBox('O PATH do usuário foi atualizado. Feche e abra o terminal para usar os comandos bene e bened.', mbInformation, MB_OK);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  AppDir, FfmpegBin: string;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    AppDir := ExpandConstant('{app}');
    FfmpegBin := AppDir + '\.tools\ffmpeg\bin';
    RemovePath(FfmpegBin);
    RemovePath(AppDir);
  end;
end;