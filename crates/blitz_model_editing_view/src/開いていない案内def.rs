//! 開いていない案内: プレハブが指す骨格のファイルが開いていないときの、開いていない理由の文と、利用者が次にすることの文の組。
//! 骨格の欄の「骨格のファイルの行」と、スキンの層の欄の自動で付けるボタンの案内が、同じ案内を使う。導き方は `プレハブが指す骨格のファイル::find開いていない案内` の1か所である。
//! 参照: `_doc/設計/骨格のファイルの実装の設計.md` の判断A3。

use blitz_design::{MValueObject, M不変Data};

/// 開いていない案内とは、プレハブが指す骨格のファイルが開いていない理由を句点を付けない1つの文にしたものと、利用者が次にすることの文の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 開いていない案内 {
    理由の文: String,
    次にすることの文: &'static str,
}

impl M不変Data for 開いていない案内 {}
impl MValueObject for 開いていない案内 {}

impl 開いていない案内 {
    /// 理由の文と次にすることの文から作る。
    pub(crate) fn from理由と次にすること(理由の文: String, 次にすることの文: &'static str) -> Self {
        Self { 理由の文, 次にすることの文 }
    }

    /// 開いていない理由の文。句点を付けない。
    pub(crate) fn 理由の文(&self) -> &str {
        &self.理由の文
    }

    /// 利用者が次にすることの文。句点で終わる。
    pub(crate) fn 次にすることの文(&self) -> &'static str {
        self.次にすることの文
    }
}
