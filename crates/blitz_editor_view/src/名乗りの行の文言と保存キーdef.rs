//! @explain @purpose @rejected @see 名乗りの行の文言と保存キー: ファイルを映すパネルの名乗りが、操作登録表へ作らせる1つの行の、メニューとボタンに出す文言と保存キーの組。
//!
//! 「新しく作る」の行と「開く」の行は、同じ組の形を持つ。文言と保存キーを別々の引数に並べると、2つの行の文字列を取り違えても型が止めないため、行ごとに組として渡す。
//! 参照: `_doc/設計/モデル編集の道具の第1段の実装の設計.md` の判断T1-1。

use blitz_design::{MValueObject, M不変Data};

use crate::保存キー;

/// @proof 名乗りの行の文言と保存キーとは、ファイルを映すパネルの名乗りが作らせる操作登録表の1行の、文言と保存キーの組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 名乗りの行の文言と保存キー {
    文言: &'static str,
    保存キー: 保存キー,
}

impl M不変Data for 名乗りの行の文言と保存キー {}
impl MValueObject for 名乗りの行の文言と保存キー {}

impl 名乗りの行の文言と保存キー {
    pub const fn from文言と保存キー(文言: &'static str, 保存キー: 保存キー) -> Self {
        Self { 文言, 保存キー }
    }

    pub fn 文言(&self) -> &'static str {
        self.文言
    }

    /// @explain ツールバーの構成を保存するときに、この行を指す保存キー。
    pub fn 保存キー(&self) -> 保存キー {
        self.保存キー
    }
}
