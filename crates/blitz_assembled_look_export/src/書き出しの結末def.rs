//! @explain 書き出しの結末: 組んだ見た目のプレハブ1つが、プロジェクトフォルダーへどう書かれたか。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 書き出しの結末とは、組んだ見た目のプレハブ1つの、書き出しの結果のことである。どの場合も、書いた先か、既にあった先のプロジェクトフォルダーからの相対パスを持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 書き出しの結末 {
    /// @explain 同じアセットの識別子のファイルが無く、新しいファイルへ書いた。
    新しく書いた {
        相対パス: String,
    },
    /// @explain 同じアセットの識別子のファイルがあり、上書きの指定で書き換えた。
    書き換えた {
        相対パス: String,
    },
    /// @explain 同じアセットの識別子のファイルが既にあり、上書きの指定が無いため書かずに飛ばした。
    既にあるため飛ばした {
        相対パス: String,
    },
}

impl M不変Data for 書き出しの結末 {}
impl MValueObject for 書き出しの結末 {}

impl 書き出しの結末 {
    pub(crate) fn to報告の文(&self) -> String {
        match self {
            Self::新しく書いた { 相対パス } => format!("新しく書いた({相対パス})"),
            Self::書き換えた { 相対パス } => format!("書き換えた({相対パス})"),
            Self::既にあるため飛ばした { 相対パス } => format!("既にあるため飛ばした({相対パス})。書き換えるには上書きを指定する"),
        }
    }
}
