//! 検査するエディターのクレート: 判断9の検査が見るエディターの実行ファイルのクレートの名前と置き場所を持ち、そのクレートのソースを集める値。
//! クレートが無いときと、ソースが1つも無いときは、判定できない理由の違反を返す。検査するものが無いことを「違反0件」と読ませないためである。

use std::path::{Path, PathBuf};

use super::super::cargo_toml_parse::パッケージ宣言のファイル名;
use super::super::dependency_whitelist::クレートの置き場;
use super::super::error::規約検査の破れ;
use super::super::violation::違反;
use super::super::ソースごとの判定::集めたソース;
use crate::file_scan;
use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;

/// クレートの中のソースの置き場の名前。
const ソースの置き場の名前: &str = "src";

/// 検査するエディターのクレートとは、エディターの実行ファイルのクレートの名前と、そのクレートが置かれたディレクトリの組のことである。
pub(super) struct 検査するエディターのクレート {
    クレート名: String,
    置き場所: PathBuf,
}

impl 検査するエディターのクレート {
    /// インストーラーの組み立てが持つクレートの名前から、リポジトリのクレートの置き場の中のディレクトリを指す。
    /// 名前をインストーラーの定数から読むのは、名前を2か所に持つと、片方だけを改めたときに検査が別のクレートを見るためである。
    pub(super) fn リポジトリの中のものを指す() -> Self {
        let クレート名 = エディターの実行ファイルのクレート::クレート名().to_string();
        let 置き場所 = Path::new(クレートの置き場).join(&クレート名);
        Self { クレート名, 置き場所 }
    }

    #[cfg(test)]
    pub(super) fn 置き場所を指して作る(クレート名: String, 置き場所: PathBuf) -> Self {
        Self { クレート名, 置き場所 }
    }

    /// クレートの宣言とソースの置き場の下の `.rs` を集める。どちらかが無ければ判定できない。
    pub(super) fn ソースを集める(&self) -> Result<集めたソース, 規約検査の破れ> {
        let クレート名 = &self.クレート名;
        let マニフェスト = self.置き場所.join(パッケージ宣言のファイル名);
        if !マニフェスト.is_file() {
            let 説明 = format!("エディターの実行ファイルのクレート {クレート名} が無い。判断9の「実行時にリポジトリのファイルを読まない」を検査できない");
            return Ok(集めたソース::判定できない(違反::ファイル単位(マニフェスト, 説明)));
        }
        let ソースの置き場 = self.置き場所.join(ソースの置き場の名前);
        let ソースの置き場の表記 = ソースの置き場.to_string_lossy().into_owned();
        let ファイル一覧 = file_scan::対象ファイル一覧を集める(&[ソースの置き場の表記.as_str()], &["rs"])?;
        if ファイル一覧.is_empty() {
            let 説明 = format!("エディターの実行ファイルのクレート {クレート名} のソースが1つも無い。判断9の「実行時にリポジトリのファイルを読まない」を検査できない");
            return Ok(集めたソース::判定できない(違反::ファイル単位(ソースの置き場, 説明)));
        }
        Ok(集めたソース::判定できる {
            ファイル一覧,
            対象の説明: format!("エディターの実行ファイルのクレート {クレート名} のソース(実行時にリポジトリを読まないこと)"),
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::super::super::cargo_toml_parse::パッケージ宣言のファイル名;
    use super::super::super::ソースごとの判定::集めたソース;
    use super::検査するエディターのクレート;

    /// 試験が一時ディレクトリの下に作るディレクトリ。試験が途中で落ちても、値を捨てるときに消す。
    struct 使い捨てのディレクトリ(PathBuf);

    impl Drop for 使い捨てのディレクトリ {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn 集める(名前: &str, 作る: fn(&Path)) -> 集めたソース {
        let ディレクトリ = 使い捨てのディレクトリ(std::env::temp_dir().join(format!("blitzdrache0-{名前}-{}", std::process::id())));
        std::fs::create_dir_all(&ディレクトリ.0).unwrap();
        作る(&ディレクトリ.0);
        検査するエディターのクレート::置き場所を指して作る("試験のエディター".to_string(), ディレクトリ.0.clone()).ソースを集める().unwrap()
    }

    fn 宣言を書く(場所: &Path) {
        std::fs::write(場所.join(パッケージ宣言のファイル名), "[package]\nname = \"試験のエディター\"\n").unwrap();
    }

    #[test]
    fn クレートの宣言が無ければ素通りさせずに判定できないとする() {
        let 集めた = 集める("宣言の無いエディターのクレート", |_| {});
        assert!(matches!(集めた, 集めたソース::判定できない(違反) if 違反.パス.ends_with(パッケージ宣言のファイル名)));
    }

    #[test]
    fn ソースが1つも無ければ素通りさせずに判定できないとする() {
        let 集めた = 集める("ソースの無いエディターのクレート", 宣言を書く);
        assert!(matches!(集めた, 集めたソース::判定できない(違反) if 違反.パス.ends_with("src")));
    }

    #[test]
    fn 宣言とソースがあればソースを集める() {
        let 集めた = 集める("ソースの在るエディターのクレート", |場所| {
            宣言を書く(場所);
            std::fs::create_dir_all(場所.join("src")).unwrap();
            std::fs::write(場所.join("src").join("main.rs"), "fn main() {}\n").unwrap();
        });
        assert!(matches!(集めた, 集めたソース::判定できる { ファイル一覧, .. } if ファイル一覧.len() == 1));
    }
}
