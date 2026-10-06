//! 第三者のライセンス表示(THIRD-PARTY-NOTICES.html)を cargo-about で作る。対象は配る実行ファイル(エディターの実行ファイルのクレート)の依存である。
//! 設定と雛形は `installer/notices/` にある。ライセンスを決められなかったクレートの判定は、ライセンス表示の生成の警告の型が持つ。
//! 参照: megaDenryu/ClipViewer の xtask/src/installer/notices.rs(同じ形に、ワークスペースのクレートを除く照合を足した)。

use std::path::{Path, PathBuf};

use super::インストーラーの組み立てのエラーの定義::インストーラーの組み立てのエラー;
use super::エディターの実行ファイルのクレートの定義::エディターの実行ファイルのクレート;
use super::ビルドの出力先の定義::ビルドの出力先;
use super::ライセンス表示の生成の警告の定義::ライセンス表示の生成の警告;
use super::リポジトリルートの定義::リポジトリルート;
use super::ワークスペースのクレート名の一覧の定義::ワークスペースのクレート名の一覧;

const 設定のファイル名: &str = "about.toml";
const 雛形のファイル名: &str = "about.hbs";
const 設定の置き場の名前: &str = "notices";

/// ライセンス表示の作り手とは、使えることを確かめた cargo-about と、その設定と雛形の置き場の組のことである。
pub(super) struct ライセンス表示の作り手 {
    リポジトリルート: リポジトリルート, // cargo-about を起動する根
    設定の置き場: PathBuf,
}

/// 書き出したことを確かめた第三者のライセンス表示のファイル。インストーラーへ入れる材料になる。
pub(super) struct 作ったライセンス表示(PathBuf);

impl ライセンス表示の作り手 {
    /// cargo-about が使えるかを確かめる。インストーラーの組み立ては長い release のビルドの前にこれを呼び、無いと分かっている状態で待たせない。
    pub(super) fn 探す(ルート: &リポジトリルート) -> Result<Self, インストーラーの組み立てのエラー> {
        let 使えるか = ルート.根で起動するcargoの命令().args(["about", "--version"]).output().is_ok_and(|結果| 結果.status.success());
        if !使えるか {
            return Err(インストーラーの組み立てのエラー::ライセンス表示を作る道具が無い);
        }
        Ok(Self {
            リポジトリルート: ルート.clone(),
            設定の置き場: ルート.インストーラーの材料の置き場().join(設定の置き場の名前),
        })
    }

    /// クレートの依存の第三者のライセンス表示を出力先へ作る。
    pub(super) fn 作る(
        &self, クレート: &エディターの実行ファイルのクレート, 自身のクレート: &ワークスペースのクレート名の一覧, 出力先: &ビルドの出力先
    ) -> Result<作ったライセンス表示, インストーラーの組み立てのエラー> {
        let 置き場所 = 出力先.インストーラーの置き場所();
        std::fs::create_dir_all(&置き場所).map_err(|誤り| インストーラーの組み立てのエラー::置き場所を作れなかった { パス: 置き場所.clone(), 誤り })?;
        let 書き出す先 = 出力先.ライセンス表示のファイル();
        println!("> cargo about generate (書き出す先: {})", 書き出す先.display());
        let 結果 = self.cargo_aboutを走らせる(クレート.クレートのマニフェストのパス(), &書き出す先)?;
        let 警告 = ライセンス表示の生成の警告::標準エラーから読む(&結果.stderr);
        if !結果.status.success() {
            return Err(インストーラーの組み立てのエラー::ライセンス表示の生成が失敗した {
                終了状態: 結果.status,
                標準エラー: 警告.全文にする(),
            });
        }
        警告.第三者のクレートが抜けていないことを確かめる(自身のクレート)?;
        Ok(作ったライセンス表示(書き出す先))
    }

    fn cargo_aboutを走らせる(&self, クレートのマニフェストのパス: &Path, 書き出す先: &Path) -> Result<std::process::Output, インストーラーの組み立てのエラー> {
        self.リポジトリルート
            .根で起動するcargoの命令()
            .args(["about", "generate", "-c"])
            .arg(self.設定の置き場.join(設定のファイル名))
            .arg("-m")
            .arg(クレートのマニフェストのパス)
            .arg("-o")
            .arg(書き出す先)
            .arg(self.設定の置き場.join(雛形のファイル名))
            .output()
            .map_err(|誤り| インストーラーの組み立てのエラー::ビルドの道具cargoを起こせなかった {
                工程: "第三者のライセンス表示の生成", 誤り
            })
    }
}

impl 作ったライセンス表示 {
    /// ISCC.exe へ渡す生のパス。
    pub(super) fn パス(&self) -> &Path {
        &self.0
    }
}
