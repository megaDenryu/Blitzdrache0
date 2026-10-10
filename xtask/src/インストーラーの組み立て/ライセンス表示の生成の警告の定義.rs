//! ライセンス表示の生成の警告: cargo about generate が標準エラーへ書いた文の全体。
//!
//! cargo-about はライセンスを決められなかったクレートを警告だけ出して表示から外す。ここでその警告を読み、
//! ワークスペース自身のクレートを除いた第三者のクレートが1つでもあれば失敗にする(黙って表示から抜けたまま配らないため)。

use super::インストーラーの組み立てのエラーの定義::インストーラーの組み立てError;
use super::パッケージ名の定義::パッケージ名;
use super::ワークスペースのクレート名の一覧の定義::ワークスペースのクレート名Set;

/// cargo-about がライセンスを決められなかったクレートを知らせる警告の文言。この後に `'<名前> <版>'` が続く。
/// cargo-about 0.9.2 の文言であることを、その版の原本(src/licenses/resolution.rs が `license` もライセンスのファイルも無いクレートで出す警告)で確かめた。
/// 注意: cargo-about を入れたときと版を上げたときは、`cargo about --version` の版と、ライセンスの無いクレートで出る警告の文言をここと照らし、版をこのコメントへ書く。文言が変わると警告を1件も拾えず、決められなかったクレートが黙って表示から抜ける。
const 決められなかった警告の見出し: &str = "unable to synthesize license expression for '";

pub(super) struct ライセンス表示の生成の警告(String);

impl ライセンス表示の生成の警告 {
    pub(super) fn from標準エラー(標準エラー: &[u8]) -> Self {
        Self(String::from_utf8_lossy(標準エラー).into_owned())
    }

    /// ライセンスを決められなかった第三者のクレートが無いかを確かめる。ワークスペース自身のクレートは第三者でないため数えない。
    pub(super) fn checkライセンスを決められなかった第三者のクレートが無いこと(
        &self, 自身のクレート: &ワークスペースのクレート名Set
    ) -> Result<(), インストーラーの組み立てError> {
        let 第三者の一覧: Vec<パッケージ名> = self.try_決められなかったクレートの名前()?.into_iter().filter(|名前| !自身のクレート.含むか(名前)).collect();
        if 第三者の一覧.is_empty() {
            Ok(())
        } else {
            Err(インストーラーの組み立てError::ライセンスを決められなかったクレートがある { クレート名の一覧: 第三者の一覧 })
        }
    }

    /// 警告の行から、ライセンスを決められなかったクレートの名前を取り出す。パッケージ名として読めない名前は、文言が変わった兆しとしてエラーにする。
    fn try_決められなかったクレートの名前(&self) -> Result<Vec<パッケージ名>, インストーラーの組み立てError> {
        self.0
            .lines()
            .filter_map(|行| 行.split_once(決められなかった警告の見出し))
            .map(|(_, 残り)| パッケージ名::try_new(残り.split(' ').next().unwrap_or_default().to_string()))
            .collect()
    }

    /// 生成が失敗したときにエラーへ載せる、標準エラーの全文。
    pub(super) fn 標準エラーの全文を取り出す(self) -> String {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::ライセンス表示の生成の警告;
    use crate::インストーラーの組み立て::インストーラーの組み立てError;
    use crate::インストーラーの組み立て::パッケージ名の定義::パッケージ名;
    use crate::インストーラーの組み立て::ワークスペースのクレート名の一覧の定義::ワークスペースのクレート名Set;

    const 自身と第三者の警告: &str = "warning: unable to synthesize license expression for 'blitz_math 0.1.0': no license\nother line\nwarning: unable to synthesize license expression for 'foo 1.2.3': x\n";

    fn 警告(文: &str) -> ライセンス表示の生成の警告 {
        ライセンス表示の生成の警告::from標準エラー(文.as_bytes())
    }

    #[test]
    fn 警告の行からクレートの名前だけを取り出す() {
        let 名前の一覧 = 警告(自身と第三者の警告).try_決められなかったクレートの名前().map_err(|誤り| 誤り.to_string());
        assert_eq!(名前の一覧, Ok(vec![パッケージ名::from定数("blitz_math"), パッケージ名::from定数("foo")]));
    }

    #[test]
    fn 第三者のクレートが1つでもあれば自身のクレートを除いて失敗にする() {
        let 自身 = ワークスペースのクレート名Set::from名前(&["blitz_math"]);
        match 警告(自身と第三者の警告).checkライセンスを決められなかった第三者のクレートが無いこと(&自身) {
            Err(インストーラーの組み立てError::ライセンスを決められなかったクレートがある { クレート名の一覧 }) => {
                assert_eq!(クレート名の一覧, vec![パッケージ名::from定数("foo")])
            }
            その他 => panic!("第三者のクレート foo だけを挙げた失敗になるはずが {その他:?} になった"),
        }
    }

    #[test]
    fn 自身のクレートだけの警告なら通す() {
        let 自身 = ワークスペースのクレート名Set::from名前(&["blitz_math", "foo"]);
        assert!(警告(自身と第三者の警告).checkライセンスを決められなかった第三者のクレートが無いこと(&自身).is_ok());
        assert!(警告("other line\n").checkライセンスを決められなかった第三者のクレートが無いこと(&自身).is_ok());
    }

    #[test]
    fn 名前として読めない警告は通さない() {
        let 自身 = ワークスペースのクレート名Set::from名前(&[]);
        let 結果 = 警告("warning: unable to synthesize license expression for '': x\n").checkライセンスを決められなかった第三者のクレートが無いこと(&自身);
        assert!(matches!(結果, Err(インストーラーの組み立てError::パッケージ名として受けられない { .. })));
    }
}
