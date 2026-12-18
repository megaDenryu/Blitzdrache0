//! @explain @purpose @contract @see 動かす層: 並べ替えで動かす層。層の行の取っ手がドラッグで運び、差し込み先の枠が受け取り、選んだ層の欄のボタンも同じ型で作る。
//! 層の識別子は形ごとに0から振るため、動かす層はファイルの中の形の識別子と組で持つ。別のファイルや別の形を映すパネルの取っ手を、このパネルの差し込み先の枠へドロップしても、ドラッグのあいだに映す形が替わっても、層の並べ替えの操作が形の違いを見て捨てる。
//! 参照: `_doc/設計/モデル編集のパネルの層の並べ替えと見せ方/任務B1の設計.md` の判断B1-2。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::層の識別子;

use crate::ファイルの中の形の識別子def::ファイルの中の形の識別子;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 動かす層 {
    形: ファイルの中の形の識別子,
    層: 層の識別子,
}

impl M不変Data for 動かす層 {}
impl MValueObject for 動かす層 {}

impl 動かす層 {
    pub(crate) fn from形と層(形: ファイルの中の形の識別子, 層: 層の識別子) -> Self {
        Self { 形, 層 }
    }

    pub(crate) fn 形(&self) -> ファイルの中の形の識別子 {
        self.形
    }

    pub(crate) fn 層(&self) -> 層の識別子 {
        self.層
    }

    /// @explain @purpose 層の行の取っ手(ドラッグ元)の識別子。同じ画面の中で重ならないように、ファイルと形と層ごとに分ける。
    pub(crate) fn 取っ手の識別子(&self) -> String {
        format!("モデル編集の層の取っ手 {} 層{}", self.形.to表記(), self.層.番号())
    }
}
