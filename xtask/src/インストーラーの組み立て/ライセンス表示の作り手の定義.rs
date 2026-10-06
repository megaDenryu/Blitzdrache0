//! 第三者のライセンス表示(THIRD-PARTY-NOTICES.html)を cargo-about で作る。対象は配る実行ファイル(エディターの実行ファイルのクレート)の依存である。
//! 設定と雛形は `installer/notices/` にある。cargo-about はライセンスを決められなかったクレートを警告だけ出して表示から外すため、
//! ここでその警告を読み、第三者のクレートが1つでもあれば失敗にする(黙って表示から抜けたまま配らないため)。
//! 参照: megaDenryu/ClipViewer の xtask/src/installer/notices.rs(同じ形に、ワークスペースのクレートを除く照合を足した)。

use std::path::{Path, PathBuf};
use std::process::Command;

use super::インストーラーの組み立てのエラーの定義::インストーラーの組み立てのエラー;
use super::エディターの実行ファイルのクレートの定義::エディターの実行ファイルのクレート;
use super::ビルドの出力先の定義::ビルドの出力先;
use super::リポジトリルートの定義::リポジトリルート;
use super::ワークスペースのクレート名の一覧の定義::ワークスペースのクレート名の一覧;

/// cargo-about がライセンスを決められなかったクレートを知らせる警告の文言。この後に `'<名前> <版>'` が続く。
const 決められなかった印: &str = "unable to synthesize license expression for '";
const 設定のファイル名: &str = "about.toml";
const 雛形のファイル名: &str = "about.hbs";
const 設定の置き場の名前: &str = "notices";

/// ライセンス表示の作り手とは、使えることを確かめた cargo-about と、その設定と雛形の置き場の組のことである。
pub(super) struct ライセンス表示の作り手 {
    リポジトリルート: PathBuf,
    設定の置き場: PathBuf,
}

/// 書き出したことを確かめた第三者のライセンス表示のファイル。インストーラーへ入れる材料になる。
pub(super) struct 作ったライセンス表示(PathBuf);

impl ライセンス表示の作り手 {
    /// cargo-about が使えるかを確かめる。インストーラーの組み立ては長い release のビルドの前にこれを呼び、無いと分かっている状態で待たせない。
    pub(super) fn 探す(ルート: &リポジトリルート) -> Result<Self, インストーラーの組み立てのエラー> {
        let 使えるか = Command::new("cargo").args(["about", "--version"]).output().is_ok_and(|結果| 結果.status.success());
        if !使えるか {
            return Err(インストーラーの組み立てのエラー::ライセンス表示を作る道具が無い);
        }
        Ok(Self {
            リポジトリルート: ルート.パス().to_path_buf(),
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
        let 結果 = self.cargo_aboutを走らせる(クレート.マニフェスト(), &書き出す先)?;
        let 警告 = String::from_utf8_lossy(&結果.stderr);
        if !結果.status.success() {
            return Err(インストーラーの組み立てのエラー::ライセンス表示の生成が失敗した {
                終了状態: 結果.status,
                標準エラー: 警告.into_owned(),
            });
        }
        let 第三者の一覧: Vec<String> = 決められなかったクレートの名前(&警告).filter(|名前| !自身のクレート.含むか(名前)).map(str::to_string).collect();
        if 第三者の一覧.is_empty() {
            Ok(作ったライセンス表示(書き出す先))
        } else {
            Err(インストーラーの組み立てのエラー::ライセンスを決められなかったクレートがある { クレート名の一覧: 第三者の一覧 })
        }
    }

    fn cargo_aboutを走らせる(&self, マニフェスト: &Path, 書き出す先: &Path) -> Result<std::process::Output, インストーラーの組み立てのエラー> {
        Command::new("cargo")
            .args(["about", "generate", "-c"])
            .arg(self.設定の置き場.join(設定のファイル名))
            .arg("-m")
            .arg(マニフェスト)
            .arg("-o")
            .arg(書き出す先)
            .arg(self.設定の置き場.join(雛形のファイル名))
            .current_dir(&self.リポジトリルート)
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

/// 警告の行から、ライセンスを決められなかったクレートの名前を取り出す。
fn 決められなかったクレートの名前(警告: &str) -> impl Iterator<Item = &str> {
    警告.lines().filter_map(|行| 行.split_once(決められなかった印)).filter_map(|(_, 残り)| 残り.split(' ').next())
}

#[cfg(test)]
mod tests {
    use super::決められなかったクレートの名前;

    #[test]
    fn 警告の行からクレートの名前だけを取り出す() {
        let 警告 = "warning: unable to synthesize license expression for 'blitz_math 0.1.0': no license\nother line\nwarning: unable to synthesize license expression for 'foo 1.2.3': x\n";
        assert_eq!(決められなかったクレートの名前(警告).collect::<Vec<_>>(), vec!["blitz_math", "foo"]);
    }
}
