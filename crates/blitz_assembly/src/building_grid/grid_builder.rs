//! ベイ格子の組み手: 升目を1つずつ置き、全部が揃ってから検査して格子を完成させる型。
//!
//! 完成した格子(`grid`)から分けるのは、呼び出しの時機が違うためである。組み手は人が升目を置くたびに動き、
//! 格子は組み立て手順を作るときに動く。
//!
//! 最初に置いた升目を覚えるのは、根を人が選ばなかったときの既定にするためである。既定を「座標の最も小さい
//! 升目」にしないのは、人が最初に置いた升目が建物の起点であるという編集の実感と合わないためである。

use super::cell::升目の宣言;
use super::cell_coordinate::升目の座標;
use super::cell_table::升目Map;
use super::error::ベイ格子の生成Error;
use super::grid::ベイ格子;
use super::grid_validation::check宣言の破れ;
use super::spanning_tree::升目をつなぐ木;

pub struct ベイ格子の組み手 {
    升目の表: 升目Map,
    最初に置いた升目: Option<升目の座標>,
}

impl ベイ格子の組み手 {
    pub fn empty() -> Self {
        Self {
            升目の表: 升目Map::empty(),
            最初に置いた升目: None,
        }
    }

    /// 名指した座標へ升目を1つ置く。同じ座標へ2度置くのは型付きエラーで拒む。
    pub fn try_升目を1つ置く(&mut self, 座標: 升目の座標, 宣言: 升目の宣言) -> Result<(), ベイ格子の生成Error> {
        self.升目の表.try_升目を1つ置く(座標, 宣言)?;
        if self.最初に置いた升目.is_none() {
            self.最初に置いた升目 = Some(座標);
        }
        Ok(())
    }

    /// 最初に置いた升目を根にして閉じる。1つも置いていなければ型付きエラーで拒む。
    pub fn try_最初に置いた升目を根にして閉じる(self) -> Result<ベイ格子, ベイ格子の生成Error> {
        let Some(根) = self.最初に置いた升目 else {
            return Err(ベイ格子の生成Error::升目が1つも無い);
        };
        self.try_根を定めて閉じる(根)
    }

    /// 人が選んだ升目を根にして閉じる。宣言の破れと、根から到達できない升目を型付きエラーで拒む。
    pub fn try_根を定めて閉じる(self, 根: 升目の座標) -> Result<ベイ格子, ベイ格子の生成Error> {
        if self.升目の表.空か() {
            return Err(ベイ格子の生成Error::升目が1つも無い);
        }
        check宣言の破れ(&self.升目の表)?;
        let つなぐ木 = 升目をつなぐ木::try_from根(&self.升目の表, 根)?;
        Ok(ベイ格子::from検査を終えた材料(self.升目の表, 根, つなぐ木))
    }
}
