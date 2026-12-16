; Blitzdrache0 のエディターの Windows のインストーラーの定義(Inno Setup 6)。
; cargo xtask installer が ISCC.exe へ AppVersion・NumericVersion・SourceExe・LookPack・NoticesFile・WebScreenDir・WebScreenDirName・OutputDir の8つを /D で渡して組み立てる。
; AppVersion は版の文字列(先行版の印を含みうる)であり、NumericVersion はそこから先行版の印を除いた数字だけのバージョンである。
; 実行ファイルの版の情報(VersionInfoVersion)は数字とピリオドだけを受けるため NumericVersion を渡し、利用者に見える版には AppVersion を使う。
; 実行ファイルの名前は SourceExe のファイル名から取る。クレート名を持つのは xtask の1か所だけにするためである。
; 既定は利用者ごとのインストール(管理者の権限が要らない。%LOCALAPPDATA%\Programs\Blitzdrache0Editor)であり、開始時の問いで全利用者向け(Program Files)も選べる。
; 入れるものは、エディターの実行ファイル・Web の画面・第三者のライセンス表示(THIRD-PARTY-NOTICES.html)・スタートメニューの入口「Blitzdrache0」・選んだときだけデスクトップの入口「Blitzdrache0」・アンインストーラーである。入口は引数なしで起動し、ブリッツランチャーが開く。
; Web の画面は、WebScreenDir(xtask がビルドした editor_browser のビルド結果)を、実行ファイルの隣の WebScreenDirName のフォルダ(Web の画面フォルダー)へ下の階層ごと写す。フォルダの名前は xtask の定数1つから受け、ゲートウェイが配るフォルダーとそろえる。
; 入れ直す前に Web の画面フォルダーを消す。ビルドし直すと名前の変わるファイルが、古いまま残らないためである。
; 前提: エディターは実行時にリポジトリの中のファイルを読まない(設計正本 _doc/設計/ネイティブ版エディター基盤.md の判断9)。この定義はリポジトリのパスをインストール先へ書き込まない。
; setup.exe のアイコンは icon\blitz_editor.ico(この定義ファイルの場所から解く)であり、エディターの build.rs が実行ファイルへ埋め込むアイコンと同じファイルである。
; ショートカットとアンインストールの表示は、実行ファイルに埋め込んだアイコンを使う([Icons] は IconFilename を書かず実行ファイルのアイコンを使い、UninstallDisplayIcon は実行ファイルを指す)。
; 注意: AppId はアップグレードとアンインストールで同じアプリだと見分ける鍵であり、インストールした後に変えてはならない。

#ifndef AppVersion
  #error AppVersion が渡されていない。cargo xtask installer から組み立てる
#endif
#ifndef NumericVersion
  #error NumericVersion が渡されていない。cargo xtask installer から組み立てる
#endif
#ifndef SourceExe
  #error SourceExe が渡されていない。cargo xtask installer から組み立てる
#endif
#ifndef NoticesFile
  #error NoticesFile が渡されていない。cargo xtask installer から組み立てる
#endif
#ifndef LookPack
  #error LookPack が渡されていない。cargo xtask installer から組み立てる
#endif
#ifndef WebScreenDir
  #error WebScreenDir が渡されていない。cargo xtask installer から組み立てる
#endif
#ifndef WebScreenDirName
  #error WebScreenDirName が渡されていない。cargo xtask installer から組み立てる
#endif
#ifndef OutputDir
  #error OutputDir が渡されていない。cargo xtask installer から組み立てる
#endif

#define ExeName ExtractFileName(SourceExe)

[Setup]
AppId={{AFDBC544-A4F3-4154-AE1D-3E62B48E7B0C}
AppName=Blitzdrache0 エディター
AppVersion={#AppVersion}
AppVerName=Blitzdrache0 エディター {#AppVersion}
AppPublisher=megaDenryu
AppPublisherURL=https://github.com/megaDenryu/Blitzdrache0
VersionInfoVersion={#NumericVersion}
VersionInfoTextVersion={#AppVersion}
DefaultDirName={autopf}\Blitzdrache0Editor
DefaultGroupName=Blitzdrache0 エディター
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Windows 10 より前の Windows では入れさせない。Vulkan の描画を確かめているのは Windows 10 と 11 だけである。
MinVersion=10.0
OutputDir={#OutputDir}
OutputBaseFilename=Blitzdrache0Editor-{#AppVersion}-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
SetupIconFile=icon\blitz_editor.ico
UninstallDisplayName=Blitzdrache0 エディター
UninstallDisplayIcon={app}\{#ExeName}

[Languages]
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[InstallDelete]
Type: filesandordirs; Name: "{app}\{#WebScreenDirName}"
Type: files; Name: "{autoprograms}\Blitzdrache0 エディター.lnk"
Type: files; Name: "{autoprograms}\ブリッツランチャー.lnk"
Type: files; Name: "{autodesktop}\Blitzdrache0 エディター.lnk"

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#LookPack}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#WebScreenDir}\*"; DestDir: "{app}\{#WebScreenDirName}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#NoticesFile}"; DestDir: "{app}"; DestName: "THIRD-PARTY-NOTICES.html"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Blitzdrache0"; Filename: "{app}\{#ExeName}"
Name: "{autodesktop}\Blitzdrache0"; Filename: "{app}\{#ExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#ExeName}"; Description: "{cm:LaunchProgram,Blitzdrache0}"; Flags: nowait postinstall skipifsilent
