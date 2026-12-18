//! @explain @contract 描画束の番号の範囲: 描画束の番号の半開区間(始まりを含み、終わりを含まない)。
//! レンダラーは番号の意味を知らない(`描画束ID` の説明)。範囲の始まりと終わりは、束の番号を種類ごとの区間で割り当てた呼び出し元が決め、レンダラーは番号が範囲に入るかだけを答える。
//! 始まりが終わり以上の範囲は、どの番号も含まない空の範囲である。空でも害が無いため、作るときに断らない。

use blitz_design::{MValueObject, M不変Data};

use super::描画束ID;

/// @explain 描画束の番号の範囲とは、描画束の番号の半開区間(始まりを含み、終わりを含まない)のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 描画束の番号の範囲 {
    始まり: 描画束ID, // この番号を含む
    終わり: 描画束ID, // この番号を含まない
}

impl M不変Data for 描画束の番号の範囲 {}
impl MValueObject for 描画束の番号の範囲 {}

impl 描画束の番号の範囲 {
    /// @explain 始まりの番号(含む)と終わりの番号(含まない)から作る。
    pub fn from始まりと終わり(始まり: 描画束ID, 終わり: 描画束ID) -> Self {
        Self { 始まり, 終わり }
    }

    pub(crate) fn 含むか(self, 束id: 描画束ID) -> bool {
        (self.始まり.番号を返す()..self.終わり.番号を返す()).contains(&束id.番号を返す())
    }
}
