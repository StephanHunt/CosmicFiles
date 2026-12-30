; CosmicFiles Official Windows Installer (Inno Setup 6)
; Build via: scripts\build-installer.ps1

#define MyAppName "CosmicFiles"
#ifndef MyAppVersion
  #define MyAppVersion "2.0.0"
#endif
#define MyAppPublisher "CosmicFiles"
#define MyAppURL "https://github.com/StephanHunt/CosmicFiles"
#define MyAppExeName "CosmicFiles.exe"
#ifndef SourceDir
  #define SourceDir "..\target\release"
#endif
#ifndef OutputDir
  #define OutputDir "..\dist"
#endif

[Setup]
AppId={{E7B4C9A1-5F2D-4C8E-9A3B-1D6F8E2C4A90}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
DisableProgramGroupPage=yes
DisableWelcomePage=no
DisableReadyPage=no
LicenseFile=..\LICENSE
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=CosmicFiles-Setup-{#MyAppVersion}-x64
SetupIconFile=..\crates\rf-app\assets\cosmicfiles.ico
UninstallDisplayName={#MyAppName}
UninstallDisplayIcon={app}\{#MyAppExeName},0
WizardStyle=modern
WizardSizePercent=110
WizardImageFile=assets\wizard-sidebar.bmp
WizardSmallImageFile=assets\wizard-small.bmp
WizardImageStretch=yes
Compression=lzma2/max
SolidCompression=yes
CloseApplications=force
CloseApplicationsFilter=*.exe,*.dll
RestartApplications=no
VersionInfoVersion={#MyAppVersion}.0
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription={#MyAppName} Setup
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppVersion}
VersionInfoCopyright=Copyright (c) 2026 StephanHunt (MIT License)

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#SourceDir}\CosmicFiles.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\directlook.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\cosmicfiles_dialog.dll"; DestDir: "{app}"; Flags: ignoreversion restartreplace uninsrestartdelete
Source: "{#SourceDir}\cosmicfiles-elevated.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\cosmicfiles-launcher.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Comment: "Fast GPU-accelerated Windows File Manager"; AppUserModelID: "velopack.cosmicfiles"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Comment: "Fast GPU-accelerated Windows File Manager"; AppUserModelID: "velopack.cosmicfiles"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\{#MyAppExeName}"; ValueType: string; ValueName: ""; ValueData: "{app}\{#MyAppExeName}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\{#MyAppExeName}"; ValueType: string; ValueName: "Path"; ValueData: "{app}"

[Run]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--after-install"; Flags: runhidden runasoriginaluser waituntilterminated
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallRun]
RunOnceId: "CosmicFilesCleanup"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--before-uninstall"; Flags: runhidden waituntilterminated

[UninstallDelete]
Type: files; Name: "{app}\cosmicfiles_dialog.old-*.dll"

[Code]
procedure StopRunningCosmicFiles();
var
  ResultCode: Integer;
  TaskKill: String;
begin
  TaskKill := ExpandConstant('{sys}\taskkill.exe');
  Exec(TaskKill, '/F /IM CosmicFiles.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(TaskKill, '/F /IM directlook.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(TaskKill, '/F /IM cosmicfiles-elevated.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopRunningCosmicFiles();
  Result := '';
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  RoamingDir, LocalDir: String;
begin
  if CurUninstallStep = usUninstall then
  begin
    StopRunningCosmicFiles();
  end
  else if (CurUninstallStep = usPostUninstall) and (not UninstallSilent()) then
  begin
    RoamingDir := ExpandConstant('{userappdata}\CosmicFiles');
    LocalDir := ExpandConstant('{localappdata}\CosmicFiles');
    if DirExists(RoamingDir) or DirExists(LocalDir) then
    begin
      if MsgBox('Do you also want to remove your CosmicFiles settings, themes, and cache data?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      begin
        if DirExists(RoamingDir) then
          DelTree(RoamingDir, True, True, True);
        if DirExists(LocalDir) then
          DelTree(LocalDir, True, True, True);
      end;
    end;
  end;
end;
