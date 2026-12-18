//! @explain @see 第三者のライセンス表示(THIRD-PARTY-NOTICES.html)を cargo-about で作る。対象は配る実行ファイル(エディターの実行ファイルのクレート)の依存である。
//! 設定と雛形は `installer/notices/` にある。この型は cargo-about の起動だけを持ち、出力から成否を判断するのは作ったライセンス表示の型である。
//! 参照: megaDenryu/ClipViewer の xtask/src/installer/notices.rs(同じ形に、ワークスペースのクレートを除く照合を足した)。

use std::process::Output;

use blitz_file::絶対ファイルパス;

use super::インストーラーの組み立てerror::インストーラーの組み立てError;
use super::エディターの実行ファイルのクレートdef::エディターの実行ファイルのクレート;
use super::ビルドの出力先def::ビルドの出力先;
use super::リポジトリルートdef::リポジトリルート;
use super::ワークスペースのクレート名の一覧def::ワークスペースのクレート名Set;
use super::作ったライセンス表示def::作ったライセンス表示;
use crate::リポジトリのパス::ライセンス表示の設定のパス;

/// @proof ライセンス表示の作り手とは、使えることを確かめた cargo-about と、その設定と雛形フォルダーの組のことである。
pub(super) struct ライセンス表示の作り手 {
    設定フォルダー: ライセンス表示の設定のパス,
}

impl ライセンス表示の作り手 {
    /// @purpose cargo-about が使えるかを確かめる。インストーラーの組み立ては長い release のビルドの前にこれを呼び、無いと分かっている状態で待たせない。
    pub(super) fn try_find(ルート: &リポジトリルート) -> Result<Self, インストーラーの組み立てError> {
        let 使えるか = ルート.リポジトリルートで起動するcargoのコマンド().args(["about", "--version"]).output().is_ok_and(|結果| 結果.status.success());
        if !使えるか {
            return Err(インストーラーの組み立てError::ライセンス表示を作る道具が無い);
        }
        Ok(Self {
            設定フォルダー: ルート.インストーラーの材料フォルダー().ライセンス表示の設定().clone(),
        })
    }

    /// @explain クレートの依存の第三者のライセンス表示を、リポジトリルートで cargo-about を起動して出力先へ作る。
    pub(super) fn try_作る(
        &self,
        ルート: &リポジトリルート,
        クレート: &エディターの実行ファイルのクレート,
        自身のクレート: &ワークスペースのクレート名Set,
        出力先: &ビルドの出力先,
    ) -> Result<作ったライセンス表示, インストーラーの組み立てError> {
        let 保存先 = 出力先.インストーラーの保存先();
        保存先.try_ディレクトリを作る().map_err(|誤り| インストーラーの組み立てError::保存先を作れなかった { パス: 保存先.clone(), 誤り })?;
        let 書き出す先 = 出力先.ライセンス表示のファイル();
        println!("> cargo about generate (書き出す先: {書き出す先})");
        let 出力 = self.try_cargo_aboutを走らせる(ルート, クレート, 書き出す先)?;
        作ったライセンス表示::try_from_cargo_aboutの出力(出力, 自身のクレート, 書き出す先.clone())
    }

    fn try_cargo_aboutを走らせる(
        &self, ルート: &リポジトリルート, クレート: &エディターの実行ファイルのクレート, 書き出す先: &絶対ファイルパス
    ) -> Result<Output, インストーラーの組み立てError> {
        ルート
            .リポジトリルートで起動するcargoのコマンド()
            .args(["about", "generate", "-c"])
            .arg(self.設定フォルダー.設定().外部の道具へ渡すパス())
            .arg("-m")
            .arg(クレート.クレートのマニフェストのパス().外部の道具へ渡すパス())
            .arg("-o")
            .arg(書き出す先.外部の道具へ渡すパス())
            .arg(self.設定フォルダー.雛形().外部の道具へ渡すパス())
            .output()
            .map_err(|誤り| インストーラーの組み立てError::ビルドの道具cargoを起こせなかった {
                工程: "第三者のライセンス表示の生成", 誤り
            })
    }
}
