//! Inno Setup のコンパイラ(ISCC.exe)を探し、インストーラーの定義ファイルから setup.exe を組み立てる。
//! 参照: megaDenryu/ClipViewer の xtask/src/installer/inno_setup.rs(同じ探し方である)。

use std::path::PathBuf;
use std::process::Command;

use super::インストーラーの組み立てのエラーの定義::インストーラーの組み立てのエラー;
use super::エディターの版の定義::エディターの版;
use super::ビルドの出力先の定義::ビルドの出力先;
use super::リポジトリルートの定義::リポジトリルート;
use super::作ったライセンス表示の定義::作ったライセンス表示;
use super::組んだエディターの実行ファイルの定義::組んだエディターの実行ファイル;

const コンパイラのファイル名: &str = "ISCC.exe";
/// エディターのインストーラーの定義ファイルの名前。インストーラーの材料の置き場の直下にある。
const 定義ファイルの名前: &str = "blitz_editor.iss";
/// 探すときに試す、Inno Setup 6 の既定のインストール先。全利用者向けに入れると前の2つ、利用者ごとに入れる(winget の既定)と最後の1つに入る。
const 既定のインストール先の候補: [インストール先の候補; 3] = [
    インストール先の候補 {
        基点のフォルダの環境変数: "ProgramFiles(x86)",
        基点からの相対フォルダ: "Inno Setup 6",
    },
    インストール先の候補 {
        基点のフォルダの環境変数: "ProgramFiles",
        基点からの相対フォルダ: "Inno Setup 6",
    },
    インストール先の候補 {
        基点のフォルダの環境変数: "LOCALAPPDATA",
        基点からの相対フォルダ: r"Programs\Inno Setup 6",
    },
];

/// インストール先の候補とは、環境変数が指す基点のフォルダと、基点からの相対フォルダの組で表した、ISCC.exe を探すフォルダ1つのことである。
struct インストール先の候補 {
    基点のフォルダの環境変数: &'static str,
    基点からの相対フォルダ: &'static str,
}

impl インストール先の候補 {
    /// 基点のフォルダの環境変数が設定されていれば、基点に相対フォルダを付けたフォルダを返す。
    fn 環境から決める(&self) -> Option<PathBuf> {
        std::env::var_os(self.基点のフォルダの環境変数).map(|基点| PathBuf::from(基点).join(self.基点からの相対フォルダ))
    }
}

/// InnoSetupのコンパイラとは、見つかった ISCC.exe(Inno Setup のコマンド行のコンパイラ)の場所と、組み立てる定義ファイルの組のことである。
pub(super) struct InnoSetupのコンパイラ {
    コンパイラ: PathBuf,
    定義ファイル: PathBuf,
}

impl InnoSetupのコンパイラ {
    /// PATH、Inno Setup 6 の既定のインストール先の順に ISCC.exe を探す。見つからなければ入れる手順を持つエラーを返す。
    pub(super) fn 探す(ルート: &リポジトリルート) -> Result<Self, インストーラーの組み立てのエラー> {
        let 検索パス = std::env::var_os("PATH").unwrap_or_default();
        let 既定のインストール先 = 既定のインストール先の候補.iter().filter_map(インストール先の候補::環境から決める);
        let コンパイラ = std::env::split_paths(&検索パス)
            .chain(既定のインストール先)
            .map(|フォルダ| フォルダ.join(コンパイラのファイル名))
            .find(|候補| 候補.is_file())
            .ok_or(インストーラーの組み立てのエラー::InnoSetupのコンパイラが無い)?;
        Ok(Self {
            コンパイラ,
            定義ファイル: ルート.インストーラーの材料の置き場().join(定義ファイルの名前),
        })
    }

    /// 定義ファイルへ版・実行ファイル・ライセンス表示・出力先を渡して setup.exe を組み立て、置いたフォルダを返す。
    pub(super) fn インストーラーを組み立てる(
        &self,
        版: &エディターの版,
        実行ファイル: &組んだエディターの実行ファイル,
        ライセンス表示: &作ったライセンス表示,
        出力先: &ビルドの出力先,
    ) -> Result<PathBuf, インストーラーの組み立てのエラー> {
        let 置き場所 = 出力先.インストーラーの置き場所();
        println!("> {} {}", self.コンパイラ.display(), self.定義ファイル.display());
        let 終了状態 = Command::new(&self.コンパイラ)
            .arg(format!("/DAppVersion={}", 版.文字列()))
            .arg(format!("/DNumericVersion={}", 版.数字だけの版()))
            .arg(format!("/DSourceExe={}", 実行ファイル.パス().display()))
            .arg(format!("/DNoticesFile={}", ライセンス表示.パス().display()))
            .arg(format!("/DOutputDir={}", 置き場所.display()))
            .arg(&self.定義ファイル)
            .status()
            .map_err(|誤り| インストーラーの組み立てのエラー::InnoSetupのコンパイラを起こせなかった { 誤り })?;
        if 終了状態.success() {
            Ok(置き場所)
        } else {
            Err(インストーラーの組み立てのエラー::InnoSetupのコンパイラが失敗した { 終了状態 })
        }
    }
}
