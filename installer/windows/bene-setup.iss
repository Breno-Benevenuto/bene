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
#define MyAppURL "https://github.com/Breno-Benevenuto/party-queue"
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
; Mesmo AppId => atualização in-place (não roda desinstalação nem apaga %AppData%\bene).
UsePreviousAppDir=yes
UsePreviousGroup=yes
UpdateUninstallLogAppName=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Atalho na área de trabalho para iniciar o servidor ({#MyServerExe})"; GroupDescription: "Atalhos:"; Flags: unchecked
Name: "powershellprofile"; Description: "Adicionar atalhos b! / b!play ao perfil do PowerShell (idempotente)"; GroupDescription: "Atalhos:"; Flags: checkedonce
Name: "repairmode"; Description: "Modo reparo: instalar só o que falta (não substituir binários nem .tools já presentes)"; GroupDescription: "Instalação:"; Flags: unchecked

[Files]
; Atualização / instalação normal: substitui binários e ferramentas (config fica em %AppData%\bene, fora do {app}).
Source: "{#StagingDir}\{#MyAppExe}"; DestDir: "{app}"; Flags: ignoreversion; Check: not IsRepairMode
Source: "{#StagingDir}\{#MyServerExe}"; DestDir: "{app}"; Flags: ignoreversion; Check: not IsRepairMode
Source: "{#StagingDir}\.tools\*"; DestDir: "{app}\.tools"; Flags: ignoreversion recursesubdirs createallsubdirs; Check: not IsRepairMode
Source: "..\..\docs\profile-snippet-b.txt"; DestDir: "{app}\docs"; Flags: ignoreversion promptifolder; DestName: "profile-snippet-b.txt"; Check: not IsRepairMode
Source: "..\..\scripts\install-profile-snippet.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion; Check: not IsRepairMode
; Modo reparo
Source: "{#StagingDir}\{#MyAppExe}"; DestDir: "{app}"; Flags: onlyifdoesntexist; Check: IsRepairMode
Source: "{#StagingDir}\{#MyServerExe}"; DestDir: "{app}"; Flags: onlyifdoesntexist; Check: IsRepairMode
Source: "{#StagingDir}\.tools\*"; DestDir: "{app}\.tools"; Flags: onlyifdoesntexist recursesubdirs createallsubdirs; Check: IsRepairMode
Source: "..\..\docs\profile-snippet-b.txt"; DestDir: "{app}\docs"; Flags: onlyifdoesntexist; DestName: "profile-snippet-b.txt"; Check: IsRepairMode
Source: "..\..\scripts\install-profile-snippet.ps1"; DestDir: "{app}\scripts"; Flags: onlyifdoesntexist; Check: IsRepairMode

[Run]
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\scripts\install-profile-snippet.ps1"" -AppDir ""{app}"""; Tasks: powershellprofile; StatusMsg: "Configurando atalhos b! no PowerShell..."; Flags: runhidden waituntilterminated; Check: not IsRepairMode

[UninstallRun]
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\scripts\install-profile-snippet.ps1"" -AppDir ""{app}"" -Uninstall"; RunOnceId: "BeneRemoveProfile"; Flags: runhidden waituntilterminated

[Icons]
Name: "{group}\Bene — servidor (bened)"; Filename: "{app}\{#MyServerExe}"
Name: "{group}\Bene — CLI (terminal)"; Filename: "{cmd}"; Parameters: "/K ""{app}\{#MyAppExe}"" --help"
Name: "{group}\Desinstalar {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Bene — servidor"; Filename: "{app}\{#MyServerExe}"; Tasks: desktopicon

[Registry]
; BENE_HOME / BENE_TOOLS_DIR: bene.exe e yt-dlp/ffplay mesmo fora da pasta de instalação.
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "BENE_HOME"; ValueData: "{app}"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "BENE_TOOLS_DIR"; ValueData: "{app}\.tools"; Flags: uninsdeletevalue

; Só na desinstalação explícita (Adicionar/remover programas ou unins000.exe) — NUNCA ao rodar o setup de novo.
[UninstallDelete]
Type: filesandordirs; Name: "{userappdata}\bene"

[Code]
function IsRepairMode: Boolean;
begin
  Result := WizardIsTaskSelected('repairmode');
end;

function BeneIsUpgrade: Boolean;
var
  UninstallKey: string;
begin
  { PrivilegesRequired=lowest => HKCU; inclui HKLM para installs antigos com elevação. }
  UninstallKey :=
    'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#SetupSetting("AppId")}_is1';
  Result :=
    RegKeyExists(HKEY_CURRENT_USER, UninstallKey) or
    RegKeyExists(HKEY_LOCAL_MACHINE, UninstallKey);
end;

function InitializeSetup(): Boolean;
begin
  Result := True;
  if BeneIsUpgrade then
    SuppressibleMsgBox(
      'Atualização do Bene: binários e ferramentas em ' + #13#10 +
      ExpandConstant('{app}') + ' serão atualizados.' + #13#10 + #13#10 +
      'Seu config e estado da party em ' + #13#10 +
      ExpandConstant('{userappdata}') + '\bene\ NÃO serão apagados.' + #13#10 +
      '(Só a desinstalação remove essa pasta.)',
      mbInformation, MB_OK, IDOK);
end;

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