//! @external @purpose ライセンス表示の生成の警告: cargo about generate が標準エラーへ書いた文の全体。
//!
//! cargo-about はライセンスを決められなかったクレートを警告だけ出して表示から外す。ここでその警告を読み、
//! ワークスペース自身のクレートを除いた第三者のクレートが1つでもあれば失敗にする(黙って表示から抜けたまま配らないため)。

use super::インストーラーの組み立てerror::インストーラーの組み立てError;
use super::パッケージ名def::パッケージ名;
use super::ワークスペースのクレート名の一覧def::ワークスペースのクレート名Set;

/// @external @contract cargo-about がライセンスを決められなかったクレートを知らせる警告の文言。この後に `'<名前> <版>'` が続く。
/// cargo-about 0.9.2 の文言であることを、その版の原本(src/licenses/resolution.rs が `license` もライセンスのファイルも無いクレートで出す警告)で確かめた。
/// 注意: cargo-about を入れたときと版を上げたときは、`cargo about --version` の版と、ライセンスの無いクレートで出る警告の文言をここと照らし、版をこのコメントへ書く。文言が変わると警告を1件も拾えず、決められなかったクレートが黙って表示から抜ける。
const ライセンス不明の警告の見出し: &str = "unable to synthesize license expression for '";

pub(crate) struct ライセンス表示の生成の警告(String);

impl ライセンス表示の生成の警告 {
    pub(crate) fn from標準エラー(標準エラー: &[u8]) -> Self {
        Self(String::from_utf8_lossy(標準エラー).into_owned())
    }

    /// @contract ライセンスを決められなかった第三者のクレートが無いかを確かめる。ワークスペース自身のクレートは第三者でないため数えない。
    pub(crate) fn checkライセンスを決められなかった第三者のクレートが無いこと(&self, 自身のクレート: &ワークスペースのクレート名Set) -> Result<(), インストーラーの組み立てError> {
        let 第三者の一覧: Vec<パッケージ名> = self.try_決められなかったクレートの名前()?.into_iter().filter(|名前| !自身のクレート.含むか(名前)).collect();
        if 第三者の一覧.is_empty() {
            Ok(())
        } else {
            Err(インストーラーの組み立てError::ライセンスを決められなかったクレートがある { クレート名の一覧: 第三者の一覧 })
        }
    }

    /// @explain 警告の行から、ライセンスを決められなかったクレートの名前を取り出す。パッケージ名として読めない名前は、文言が変わった兆しとしてエラーにする。
    fn try_決められなかったクレートの名前(&self) -> Result<Vec<パッケージ名>, インストーラーの組み立てError> {
        self.0
            .lines()
            .filter_map(|行| 行.split_once(ライセンス不明の警告の見出し))
            .map(|(_, 残り)| パッケージ名::try_new(残り.split(' ').next().unwrap_or_default().to_string()))
            .collect()
    }

    /// @explain 生成が失敗したときにエラーへ載せる、標準エラーの全文。
    pub(super) fn 標準エラーの全文を取り出す(self) -> String {
        self.0
    }
}
