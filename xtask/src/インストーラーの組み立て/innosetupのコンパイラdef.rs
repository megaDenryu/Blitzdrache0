//! @explain @see Inno Setup のコンパイラ(ISCC.exe)を探し、インストーラーの定義ファイルから setup.exe を組み立てる。
//! 参照: megaDenryu/ClipViewer の xtask/src/installer/inno_setup.rs(同じ探し方である)。

use std::process::Command;

use blitz_file::{ディレクトリList, 絶対ディレクトリパス, 絶対ファイルパス};

use super::インストーラーの組み立てerror::インストーラーの組み立てError;
use super::エディターのバージョンdef::エディターのバージョン;
use super::ビルドの出力先def::ビルドの出力先;
use super::リポジトリルートdef::リポジトリルート;
use super::作ったライセンス表示def::作ったライセンス表示;
use super::組んだエディターの実行ファイルdef::組んだエディターの実行ファイル;
use crate::webの画面のコピー::WEBの画面のフォルダーの名前;
use crate::ブラウザ側の取り揃え::ブラウザ側def::ブラウザ側のビルド結果;

blitz_file::パスの木! {
    InnoSetupのフォルダーのパス {
        /// @explain コマンド行のコンパイラ。
        コンパイラ: ファイル = "ISCC.exe",
    }
}

blitz_file::パスの木! {
    /// @external プログラムのフォルダー(全利用者向けの `ProgramFiles(x86)`・`ProgramFiles` と、利用者ごとの `LOCALAPPDATA` の下の `Programs`)の中身。
    プログラムのフォルダーのパス {
        /// @external Inno Setup 6 の既定のインストール先。
        既定のインストール先: ディレクトリ(InnoSetupのフォルダーのパス) = "Inno Setup 6",
    }
}

blitz_file::パスの木! {
    /// @external 利用者ごとのアプリのデータのフォルダ(`LOCALAPPDATA`)の中で、利用者ごとに入れたとき(winget の既定)の Inno Setup 6 の既定のインストール先。
    利用者のアプリのデータのパス {
        /// @external 利用者ごとに入れたプログラムのフォルダー。
        プログラム: ディレクトリ(プログラムのフォルダーのパス) = "Programs",
    }
}

/// @external 探すときに試す、Inno Setup 6 の既定のインストール先。全利用者向けに入れると前の2つ、利用者ごとに入れる(winget の既定)と最後の1つに入る。
fn 既定のインストール先() -> Vec<InnoSetupのフォルダーのパス> {
    let 全利用者 = ["ProgramFiles(x86)", "ProgramFiles"]
        .into_iter()
        .filter_map(|変数| 絶対ディレクトリパス::try_from環境変数(変数).ok())
        .map(|基点| プログラムのフォルダーのパス::ルートから組み立てる(基点).既定のインストール先().clone());
    let 利用者ごと = 絶対ディレクトリパス::try_from環境変数("LOCALAPPDATA")
        .ok()
        .map(|基点| 利用者のアプリのデータのパス::ルートから組み立てる(基点).プログラム().既定のインストール先().clone());
    全利用者.chain(利用者ごと).collect()
}

/// @proof InnoSetupのコンパイラとは、見つかった ISCC.exe(Inno Setup のコマンド行のコンパイラ)の場所と、組み立てる定義ファイルの組のことである。
pub(super) struct InnoSetupのコンパイラ {
    コンパイラ: 絶対ファイルパス,
    定義ファイル: 絶対ファイルパス,
}

impl InnoSetupのコンパイラ {
    /// @explain PATH、Inno Setup 6 の既定のインストール先の順に ISCC.exe を探す。見つからなければ入れる手順を持つエラーを返す。
    pub(super) fn try_find(ルート: &リポジトリルート) -> Result<Self, インストーラーの組み立てError> {
        let コンパイラ = ディレクトリList::from環境変数("PATH")
            .into_iter()
            .map(InnoSetupのフォルダーのパス::ルートから組み立てる)
            .chain(既定のインストール先())
            .map(|フォルダ| フォルダ.コンパイラ().clone())
            .find(絶対ファイルパス::在るか)
            .ok_or(インストーラーの組み立てError::InnoSetupのコンパイラが無い)?;
        Ok(Self {
            コンパイラ,
            定義ファイル: ルート.インストーラーの材料フォルダー().エディターのインストーラーの定義().clone(),
        })
    }

    /// @explain 定義ファイルへ版・実行ファイル・ライセンス表示・Web の画面のビルド結果とそのフォルダーの名前・出力先を渡して setup.exe を組み立て、置いたフォルダを返す。
    pub(super) fn try_インストーラーを組み立てる(
        &self,
        版: &エディターのバージョン,
        実行ファイル: &組んだエディターの実行ファイル,
        ライセンス表示: &作ったライセンス表示,
        画面: &ブラウザ側のビルド結果,
        見た目: &絶対ファイルパス,
        出力先: &ビルドの出力先,
    ) -> Result<絶対ディレクトリパス, インストーラーの組み立てError> {
        let 保存先 = 出力先.インストーラーの保存先().clone();
        println!("> {} {}", self.コンパイラ, self.定義ファイル);
        let 終了状態 = Command::new(self.コンパイラ.外部の道具へ渡すパス())
            .arg(format!("/DAppVersion={}", 版.文字列()))
            .arg(format!("/DNumericVersion={}", 版.数字だけのバージョン()))
            .arg(format!("/DSourceExe={}", 実行ファイル.パス()))
            .arg(format!("/DLookPack={見た目}"))
            .arg(format!("/DNoticesFile={}", ライセンス表示.パス()))
            .arg(format!("/DWebScreenDir={}", 画面.ディレクトリ()))
            .arg(format!("/DWebScreenDirName={WEBの画面のフォルダーの名前}"))
            .arg(format!("/DOutputDir={保存先}"))
            .arg(self.定義ファイル.外部の道具へ渡すパス())
            .status()
            .map_err(|誤り| インストーラーの組み立てError::InnoSetupのコンパイラを起こせなかった { 誤り })?;
        if 終了状態.success() {
            Ok(保存先)
        } else {
            Err(インストーラーの組み立てError::InnoSetupのコンパイラが失敗した { 終了状態 })
        }
    }
}
