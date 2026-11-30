//! 書き出す絵の名前: 書き出しが1枚ずつ描いて読み戻す絵を見分ける名前と、書き出す順。名前は、出力フォルダーのファイル名のキーになる。
//! 今は1つのデザインの今の1画面が1枚であり、名前はデザインだけを持つ。節と頁で分けるときは、この型へ節と頁の番号を足し、表記へ並べる。
//! 書き出す順は、`画面のデザイン` の選択肢を `_` なしの `match` で並べる。デザインを足すと、この `match` がコンパイルで落ち、書き出しから漏れない。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::画面のデザイン;

/// 書き出す絵の名前とは、書き出しが1枚ずつ描いて読み戻す絵を見分ける、その絵のデザインのことである。表記はファイル名のキーになり、名前からデザインが読める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 書き出す絵の名前 {
    デザイン: 画面のデザイン,
}

impl M不変Data for 書き出す絵の名前 {}
impl MValueObject for 書き出す絵の名前 {}

impl 書き出す絵の名前 {
    /// 書き出しが最初に描く絵。
    pub(crate) const fn 最初の絵() -> Self {
        Self { デザイン: 画面のデザイン::標準 }
    }

    /// この絵の次に描く絵。最後の絵なら None を返す。
    pub(crate) const fn 次の絵(self) -> Option<Self> {
        match self.デザイン {
            画面のデザイン::標準 => Some(Self { デザイン: 画面のデザイン::ミュシャ風 }),
            画面のデザイン::ミュシャ風 => None,
        }
    }

    /// この絵を描くデザイン。
    pub(crate) const fn デザイン(self) -> 画面のデザイン {
        self.デザイン
    }
}

impl fmt::Display for 書き出す絵の名前 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        let デザインの名前 = match self.デザイン {
            画面のデザイン::標準 => "標準",
            画面のデザイン::ミュシャ風 => "ミュシャ風",
        };
        フォーマッタ.write_str(デザインの名前)
    }
}
