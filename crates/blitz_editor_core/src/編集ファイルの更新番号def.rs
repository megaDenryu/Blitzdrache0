//! @purpose @explain @see 開いている編集ファイルが、適用・取り消し・やり直しのたびに1つ進める番号。履歴の位置は取り消しで前の位置へ戻るため、外の層は位置からは変更が起きたことと通知の前後を判定できない。更新番号は戻らないため、変わるたびに新しい値になる。
//!
//! 層3は更新番号を作るメソッドと進めるメソッドを外へ出さず、番号を読むメソッドだけを出す。外の層(Web の契約)は、通信で受けた番号を今の番号と比べる。
//! blitz_editor の `開いているファイルの識別子と履歴位置`(識別子と履歴の位置の組で、画面を描き直すかを決める)とは別の概念である。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「この文書の語」「判断2」。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 編集ファイルの更新番号とは、開いている編集ファイルが、適用・取り消し・やり直しのたびに1つ進める、増える一方の番号のことである。同じ開いている編集ファイルの中でだけ比べる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 編集ファイルの更新番号(u64);

impl M不変Data for 編集ファイルの更新番号 {}
impl MValueObject for 編集ファイルの更新番号 {}

impl 編集ファイルの更新番号 {
    // @explain 開いた時点の更新番号。
    pub(crate) const fn new() -> Self {
        Self(0)
    }

    // @explain 1つ進めた更新番号。
    #[must_use]
    pub(crate) fn 次の更新番号(self) -> Self {
        match self.0.checked_add(1) {
            Some(次) => Self(次),
            None => panic!("編集ファイルの更新番号が u64 の上限に達した。1つの開いている編集ファイルを 2 の 64 乗回書き換えることは起きないという前提が破れた"),
        }
    }

    /// @explain 更新番号の値。通信で受けた番号と今の番号を比べるために読む。
    pub fn 番号(&self) -> u64 {
        self.0
    }
}
