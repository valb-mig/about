#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef App
  #define App "..\release\windows\about"
#endif
#ifndef Out
  #define Out "..\release"
#endif
#define Guid "7D0B6E0C-5B0F-4C55-9C5E-3A4C1C8E9B52"

[Setup]
AppId={{{#Guid}}
AppName=about
AppVersion={#Version}
AppVerName=about {#Version}
AppPublisher=valb-mig
AppPublisherURL=https://github.com/valb-mig/about
AppSupportURL=https://github.com/valb-mig/about/issues
DefaultDirName={localappdata}\Programs\about
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
DisableWelcomePage=yes
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
ShowLanguageDialog=no
CloseApplications=no
RestartApplications=no
ChangesEnvironment=yes
WizardStyle=modern hidebevels
SetupIconFile=..\assets\logo\about.ico
UninstallDisplayIcon={app}\about.exe
UninstallDisplayName=about
OutputDir={#Out}
OutputBaseFilename=about-setup
Compression=lzma2/max
SolidCompression=yes

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Files]
Source: "setup\claro\*"; DestDir: "{tmp}\claro"; Flags: dontcopy
Source: "setup\escuro\*"; DestDir: "{tmp}\escuro"; Flags: dontcopy
Source: "{#App}\about.exe"; DestDir: "{app}"; Flags: ignoreversion; BeforeInstall: Say('Copiando o about')
Source: "{#App}\bin\about.exe"; DestDir: "{app}\bin"; Flags: ignoreversion; BeforeInstall: Aside
Source: "setup\*"; DestDir: "{app}\setup"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{userprograms}\about"; Filename: "{app}\about.exe"; BeforeInstall: Say('Criando atalhos')
Name: "{userdesktop}\about"; Filename: "{app}\about.exe"

[UninstallDelete]
Type: files; Name: "{app}\bin\about.old"

[Code]
const
  W = 540;
  H = 360;
  Mark = 56;
  Frames = 31;
  Spins = 12;
  Click = $00F5;
  Entry = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{' + '{#Guid}' + '}_is1';
  Env = 'Environment';

var
  Art: String;
  Ink, Sub, Paper, Box, Line: TColor;
  Logo: TBitmapImage;
  LogoFrame, Turn: Integer;
  Timer: NativeUInt;
  Title, Note, Stop: TNewStaticText;
  Bar, Fill: TPanel;
  Boxes: array[0..2] of TPanel;
  Rows: array[0..2] of TNewStaticText;
  Ticks, Spinner: array[0..2] of TBitmapImage;
  Steps: TStringList;
  Open, Done, Toggle: TBitmapButton;
  Dialog: TSetupForm;
  Finished, Wipe, Removing, Installing, Agreed: Boolean;

function SetTimer(Wnd: HWND; Id: NativeUInt; Elapse: LongWord; Func: NativeInt): NativeUInt; external 'SetTimer@user32.dll stdcall';
function KillTimer(Wnd: HWND; Id: NativeUInt): Integer; external 'KillTimer@user32.dll stdcall';
function DwmSetWindowAttribute(Wnd: HWND; Attr: LongWord; var Value: Integer; Size: LongWord): Integer; external 'DwmSetWindowAttribute@dwmapi.dll stdcall delayload';

function Given(Option: String): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), Option) = 0 then
      Result := True;
end;

function Quiet: Boolean;
begin
  Result := Given('/VERYSILENT');
end;

procedure Dress;
begin
  if IsWinDark then begin
    Ink := $EBEDED;
    Sub := $919696;
    Paper := $181818;
    Box := $262626;
    Line := $303030;
  end else begin
    Ink := $2B2014;
    Sub := $716659;
    Paper := $FFFFFF;
    Box := $F3F1EF;
    Line := $E3DED9;
  end;
end;

function Tone: String;
begin
  if IsWinDark then
    Result := 'escuro\'
  else
    Result := 'claro\';
end;

procedure Corner(F: TForm);
var
  V: Integer;
begin
  try
    V := 2;
    DwmSetWindowAttribute(F.Handle, 33, V, 4);
    V := Line;
    DwmSetWindowAttribute(F.Handle, 34, V, 4);
  except
  end;
end;

procedure Shape(F: TForm);
begin
  F.BorderStyle := bsNone;
  F.Color := Paper;
  F.ClientWidth := ScaleX(W);
  F.ClientHeight := ScaleY(H);
end;

function Text(P: TWinControl; X, Y, Width, Size: Integer; Bold: Boolean; Color: TColor; Align: TAlignment; S: String): TNewStaticText;
begin
  Result := TNewStaticText.Create(P);
  Result.Parent := P;
  Result.AutoSize := False;
  Result.WordWrap := True;
  Result.Alignment := Align;
  Result.Color := Paper;
  if Bold then
    Result.Font.Name := 'Segoe UI Semibold'
  else
    Result.Font.Name := 'Segoe UI';
  Result.Font.Size := Size;
  Result.Font.Color := Color;
  Result.SetBounds(ScaleX(X), ScaleY(Y), ScaleX(Width), ScaleY(40));
  Result.Caption := S;
  Result.AdjustHeight;
end;

function Clip(P: TWinControl; X, Y, Width, Height: Integer): TPanel;
begin
  Result := TPanel.Create(P);
  Result.Parent := P;
  Result.BevelOuter := bvNone;
  Result.ParentBackground := False;
  Result.Color := Paper;
  Result.Caption := '';
  Result.SetBounds(ScaleX(X), ScaleY(Y), ScaleX(Width), ScaleY(Height));
end;

function Picture(P: TWinControl; Name: String; X, Y, Width, Height: Integer): TBitmapImage;
begin
  Result := TBitmapImage.Create(P);
  Result.Parent := P;
  Result.BackColor := Paper;
  Result.Stretch := True;
  Result.PngImage.LoadFromFile(Art + Name);
  Result.SetBounds(ScaleX(X), ScaleY(Y), ScaleX(Width), ScaleY(Height));
end;

function Button(P: TWinControl; Name: String; X, Y, Width, Height: Integer; Back: TColor): TBitmapButton;
begin
  Result := TBitmapButton.Create(P);
  Result.Parent := P;
  Result.BackColor := Back;
  Result.Stretch := True;
  Result.Cursor := crHand;
  Result.PngImage.LoadFromFile(Art + Name);
  Result.SetBounds(ScaleX(X) - 2, ScaleY(Y) - 2, ScaleX(Width) + 4, ScaleY(Height) + 4);
end;

procedure Frame(F: TForm; Dim: Boolean);
var
  Hole: TPanel;
begin
  Shape(F);
  Hole := Clip(F, 242, 40, Mark, Mark);
  if Dim then begin
    Logo := Picture(Hole, 'apagada.png', 0, 0, Mark, Mark);
    LogoFrame := Frames - 1;
  end else begin
    Logo := Picture(Hole, 'escrita.png', 0, 0, Mark * Frames, Mark);
    LogoFrame := 0;
  end;
  Title := Text(F, 0, 109, W, 13, True, Ink, taCenter, '');
  Note := Text(F, 80, 135, 380, 10, False, Sub, taCenter, '');
  Text(F, 28, 326, 200, 9, False, Sub, taLeftJustify, 'about {#Version}');
end;

procedure SetBar(Pos, Max: Integer);
begin
  if (Bar <> nil) and (Max > 0) then
    Fill.Width := Int64(Bar.Width) * Pos div Max;
end;

procedure Render;
var
  I, N, First, K: Integer;
  Live: Boolean;
begin
  N := Steps.Count;
  First := N - 3;
  if First < 0 then
    First := 0;
  for I := 0 to 2 do begin
    K := First + I;
    Rows[I].Visible := K < N;
    Boxes[I].Visible := K < N;
    if K < N then begin
      Live := (K = N - 1) and not Finished;
      Rows[I].Caption := Steps[K];
      if Live then
        Rows[I].Font.Color := Ink
      else
        Rows[I].Font.Color := Sub;
      Ticks[I].Visible := not Live;
      Spinner[I].Visible := Live;
    end;
  end;
end;

procedure Say(S: String);
begin
  if Steps = nil then
    exit;
  if (Steps.Count > 0) and (Steps[Steps.Count - 1] = S) then
    exit;
  Steps.Add(S);
  Render;
end;

procedure Aside;
var
  Old, Gone: String;
begin
  Old := ExpandConstant('{app}\bin\about.exe');
  Gone := ExpandConstant('{app}\bin\about.old');
  DeleteFile(Gone);
  RenameFile(Old, Gone);
  Say('Preparando o comando do terminal');
end;

procedure Tick(Wnd: HWND; Msg: LongWord; Id: NativeUInt; Time: LongWord);
var
  I: Integer;
begin
  if (Logo <> nil) and (LogoFrame < Frames - 1) then begin
    LogoFrame := LogoFrame + 1;
    Logo.Left := -ScaleX(Mark) * LogoFrame;
  end;
  Turn := (Turn + 1) mod (Spins * 2);
  for I := 0 to 2 do
    if Spinner[I] <> nil then
      Spinner[I].Left := -ScaleX(14) * (Turn div 2);
  if Installing and not Finished then
    SetBar(WizardForm.ProgressGauge.Position, WizardForm.ProgressGauge.Max);
  if Removing and (UninstallProgressForm <> nil) then
    SetBar(UninstallProgressForm.ProgressBar.Position, UninstallProgressForm.ProgressBar.Max);
end;

procedure Progress(F: TForm);
var
  I: Integer;
begin
  Bar := Clip(F, 120, 149, 300, 3);
  Picture(Bar, 'trilho.png', 0, 0, 300, 3);
  Fill := Clip(Bar, 0, 0, 0, 3);
  Picture(Fill, 'carga.png', 0, 0, 300, 3);
  for I := 0 to 2 do begin
    Boxes[I] := Clip(F, 120, 170 + I * 24, 14, 14);
    Ticks[I] := Picture(Boxes[I], 'visto.png', 0, 0, 14, 14);
    Spinner[I] := Picture(Boxes[I], 'giro.png', 0, 0, 14 * Spins, 14);
    Rows[I] := Text(F, 142, 168 + I * 24, 278, 10, False, Sub, taLeftJustify, '');
  end;
  Steps := TStringList.Create;
  Render;
end;

procedure Start;
begin
  Timer := SetTimer(0, 0, 40, CreateCallback(@Tick));
end;

procedure Halt;
begin
  if Timer <> 0 then
    KillTimer(0, Timer);
  Timer := 0;
end;

procedure Press(B: TButton);
begin
  PostMessage(B.Handle, Click, 0, 0);
end;

procedure StopClick(Sender: TObject);
begin
  Press(WizardForm.CancelButton);
end;

procedure DoneClick(Sender: TObject);
begin
  Press(WizardForm.NextButton);
end;

procedure OpenClick(Sender: TObject);
var
  Rc: Integer;
begin
  ExecAsOriginalUser(ExpandConstant('{app}\about.exe'), '', '', SW_SHOWNORMAL, ewNoWait, Rc);
  DoneClick(Sender);
end;

procedure YesClick(Sender: TObject);
begin
  Agreed := True;
  Dialog.Close;
end;

procedure NoClick(Sender: TObject);
begin
  Agreed := False;
  Dialog.Close;
end;

function Sheet(Dim: Boolean; Head, Body: String): TSetupForm;
begin
  Result := CreateCustomForm(W, H, True, True);
  Dialog := Result;
  Frame(Result, Dim);
  if not Dim then begin
    LogoFrame := Frames - 1;
    Logo.Left := -ScaleX(Mark) * LogoFrame;
  end;
  Title.Caption := Head;
  Note.Caption := Body;
  Note.AdjustHeight;
end;

function Ask(F: TSetupForm): Boolean;
begin
  F.Position := poScreenCenter;
  Corner(F);
  Agreed := False;
  F.ShowModal;
  Result := Agreed;
  Logo := nil;
  F.Free;
end;

function Leave(Exe: String): Boolean;
var
  Rc: Integer;
  F: TSetupForm;
begin
  Result := True;
  if not FileExists(Exe) then
    exit;
  if not Exec(Exe, '--quit', '', SW_HIDE, ewWaitUntilTerminated, Rc) then
    exit;
  if Rc = 0 then
    exit;
  Result := False;
  if Quiet then
    exit;
  F := Sheet(False, 'Um agente está trabalhando', 'Para continuar, o about precisa fechar. O que o agente já fez fica guardado, e você retoma de onde parou.');
  Button(F, 'continuar.png', 138, 192, 156, 36, Paper).OnClick := @YesClick;
  Button(F, 'depois.png', 302, 192, 100, 36, Paper).OnClick := @NoClick;
  if not Ask(F) then
    exit;
  Result := Exec(Exe, '--quit --force', '', SW_HIDE, ewWaitUntilTerminated, Rc) and (Rc = 0);
  if not Result then
    MsgBox('Não deu para fechar o about. Feche o app e tente de novo.', mbError, MB_OK);
end;

procedure Hide;
begin
  WizardForm.NextButton.Top := ScaleY(H) + 100;
  WizardForm.BackButton.Top := ScaleY(H) + 100;
  WizardForm.CancelButton.Top := ScaleY(H) + 100;
end;

function InitializeSetup: Boolean;
begin
  Dress;
  Art := ExpandConstant('{tmp}\') + Tone;
  ForceDirectories(Art);
  ExtractTemporaryFiles('{tmp}\' + Tone + '*');
  Result := Leave(ExpandConstant('{localappdata}\Programs\about\about.exe'));
end;

procedure InitializeWizard;
begin
  Frame(WizardForm, False);
  WizardForm.OuterNotebook.Visible := False;
  Hide;
  Title.Caption := 'Instalando o about';
  Progress(WizardForm);
  Stop := Text(WizardForm, 412, 326, 100, 9, False, Sub, taRightJustify, 'Cancelar');
  Stop.Cursor := crHand;
  Stop.OnClick := @StopClick;
  Open := Button(WizardForm, 'abrir.png', 167, 174, 120, 36, Paper);
  Open.OnClick := @OpenClick;
  Open.Visible := False;
  Done := Button(WizardForm, 'fechar.png', 295, 174, 78, 36, Paper);
  Done.OnClick := @DoneClick;
  Done.Visible := False;
  Say('Preparando a instalação');
  Installing := True;
  Start;
end;

procedure Finish;
var
  I: Integer;
begin
  Finished := True;
  Bar.Visible := False;
  Stop.Visible := False;
  for I := 0 to 2 do begin
    Rows[I].Visible := False;
    Boxes[I].Visible := False;
  end;
  Title.Caption := 'Pronto';
  Note.Caption := 'O about ficou no menu Iniciar e na área de trabalho.';
  Note.AdjustHeight;
  Open.Visible := True;
  Done.Visible := True;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  Hide;
  Corner(WizardForm);
  if CurPageID = wpReady then
    Press(WizardForm.NextButton);
  if CurPageID = wpFinished then
    Finish;
end;

procedure Reach(Add: Boolean);
var
  Bin, Path: String;
begin
  Bin := ExpandConstant('{app}\bin');
  if not RegQueryStringValue(HKCU, Env, 'Path', Path) then
    Path := '';
  if Pos(';' + Lowercase(Bin) + ';', ';' + Lowercase(Path) + ';') > 0 then begin
    if Add then
      exit;
    Path := ';' + Path + ';';
    StringChangeEx(Path, ';' + Bin + ';', ';', True);
    Path := Copy(Path, 2, Length(Path) - 2);
  end else begin
    if not Add then
      exit;
    if (Path <> '') and (Path[Length(Path)] <> ';') then
      Path := Path + ';';
    Path := Path + Bin;
  end;
  RegWriteExpandStringValue(HKCU, Env, 'Path', Path);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then begin
    Reach(True);
    RegWriteStringValue(HKCU, Entry, 'UninstallString', '"' + ExpandConstant('{uninstallexe}') + '" /SILENT');
  end;
end;

procedure DeinitializeSetup;
var
  Rc: Integer;
begin
  Halt;
  if Given('/REOPEN') then
    Exec(ExpandConstant('{localappdata}\Programs\about\about.exe'), '', '', SW_SHOWNORMAL, ewNoWait, Rc);
end;

procedure ToggleClick(Sender: TObject);
begin
  Wipe := not Wipe;
  if Wipe then
    Toggle.PngImage.LoadFromFile(Art + 'chave-on.png')
  else
    Toggle.PngImage.LoadFromFile(Art + 'chave.png');
  Toggle.Invalidate;
end;

function Confirm: Boolean;
var
  F: TSetupForm;
  Words: TNewStaticText;
begin
  F := Sheet(True, 'Desinstalar o about?', 'O app sai do computador. Suas threads e conversas ficam guardadas, a não ser que você marque abaixo.');
  Picture(F, 'pergunta.png', 60, 190, 420, 46);
  Words := Text(F, 74, 204, 330, 10, False, Ink, taLeftJustify, 'Apagar também threads, conversas e perfis');
  Words.Color := Box;
  Toggle := Button(F, 'chave.png', 426, 201, 40, 24, Box);
  Toggle.OnClick := @ToggleClick;
  Button(F, 'desinstalar.png', 167, 256, 108, 36, Paper).OnClick := @YesClick;
  Button(F, 'cancelar.png', 283, 256, 90, 36, Paper).OnClick := @NoClick;
  Result := Ask(F);
end;

function InitializeUninstall: Boolean;
var
  From: String;
  Found: TFindRec;
begin
  Dress;
  if not Quiet then begin
    From := ExpandConstant('{app}\setup\') + Tone;
    Art := AddBackslash(GetTempDir) + 'about-setup\';
    ForceDirectories(Art);
    if FindFirst(From + '*.png', Found) then
    try
      repeat
        FileCopy(From + Found.Name, Art + Found.Name, False);
      until not FindNext(Found);
    finally
      FindClose(Found);
    end;
  end;
  Result := (Quiet or Confirm) and Leave(ExpandConstant('{app}\about.exe'));
end;

procedure InitializeUninstallProgressForm;
begin
  if Quiet then
    exit;
  Frame(UninstallProgressForm, True);
  UninstallProgressForm.OuterNotebook.Visible := False;
  UninstallProgressForm.CancelButton.Top := ScaleY(H) + 100;
  Title.Caption := 'Desinstalando o about';
  Progress(UninstallProgressForm);
  Removing := True;
  Corner(UninstallProgressForm);
  Start;
end;

procedure Farewell;
var
  F: TSetupForm;
  Body: String;
begin
  if Wipe then
    Body := 'Suas threads, conversas e perfis também foram apagados.'
  else
    Body := 'Suas threads e conversas continuam no computador, para quando você voltar.';
  F := Sheet(True, 'O about foi removido', Body);
  Button(F, 'fechar.png', 231, 192, 78, 36, Paper).OnClick := @YesClick;
  Ask(F);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then begin
    Say('Removendo o app e os atalhos');
    Reach(False);
  end;
  if CurUninstallStep = usPostUninstall then begin
    Removing := False;
    Halt;
    if Wipe then
      DelTree(ExpandConstant('{localappdata}\about'), True, True, True);
    if not Quiet then
      Farewell;
  end;
end;

procedure DeinitializeUninstall;
begin
  Halt;
  if Art <> '' then
    DelTree(Art, True, True, True);
end;
