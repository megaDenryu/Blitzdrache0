//! @explain 編集の状態の観測: 開発用の起動が、描画の前に読む編集の状態。台本の「状態を書き出す」と「ギズモの取っ手を指す」が読む。
//! エディターが描画の前に組んで材料へ添える(`描画開始前の材料::with編集の状態の観測`)。ギズモの取っ手の位置は、エディターがギズモの図形から答えられるときだけ持つ。持たないときは、取っ手を指す行を失敗に数える。

use blitz_design::{M不変Data, M観測結果};
use blitz_editor_core::座標軸;
use blitz_render::提示画像の中の物理画素の位置;

use super::ギズモの取っ手の画素def::ギズモの取っ手の画素;
use super::取っ手の画素の検索error::取っ手の画素の検索Error;
use super::状態の行def::状態の行;

/// @explain 編集の状態の観測とは、描画の前の編集の状態を1行にした文字列と、表示中のギズモの取っ手の位置(エディターが答えられるとき)の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 編集の状態の観測 {
    状態の行: 状態の行,
    取っ手の画素list: Option<Vec<ギズモの取っ手の画素>>, // None は、エディターが位置を答えていないこと。空は、ギズモが出ていないこと
}

impl M不変Data for 編集の状態の観測 {}
impl M観測結果 for 編集の状態の観測 {}

impl 編集の状態の観測 {
    /// @explain 状態の行と、取っ手の位置(答えられないときは None)から作る。
    pub fn from状態の行と取っ手の画素list(状態の行: 状態の行, 取っ手の画素list: Option<Vec<ギズモの取っ手の画素>>) -> Self {
        Self { 状態の行, 取っ手の画素list }
    }

    pub fn 状態の行(&self) -> &状態の行 {
        &self.状態の行
    }

    /// @explain 軸の取っ手をつかめる点の位置を探す。位置を答えていないか、その軸の取っ手が無いときは、理由を返す。
    pub fn try_find取っ手の位置(&self, 軸: 座標軸) -> Result<提示画像の中の物理画素の位置, 取っ手の画素の検索Error> {
        let list = self.取っ手の画素list.as_ref().ok_or(取っ手の画素の検索Error::観測が無い)?;
        list.iter().find(|取っ手| 取っ手.軸() == 軸).map(ギズモの取っ手の画素::位置).ok_or(取っ手の画素の検索Error::取っ手が出ていない(軸))
    }
}
