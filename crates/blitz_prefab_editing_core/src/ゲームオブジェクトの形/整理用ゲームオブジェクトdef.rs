//! @explain @see 整理用ゲームオブジェクト: 整理のためにゲームオブジェクトをまとめるだけで、Transform(ローカル変換)を持たないゲームオブジェクト。根はこの種類である。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断3。

use blitz_design::{MValueObject, M不変Data};

use crate::ゲームオブジェクトの名前;

/// @proof @contract 整理用ゲームオブジェクトとは、ゲームオブジェクトをまとめるだけで、ローカル変換を持たないゲームオブジェクトの中身のことである。子のローカル変換は、整理用ゲームオブジェクトの親の空間で決まる。コンポーネントを持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 整理用ゲームオブジェクト {
    名前: ゲームオブジェクトの名前,
}

impl M不変Data for 整理用ゲームオブジェクト {}
impl MValueObject for 整理用ゲームオブジェクト {}

impl 整理用ゲームオブジェクト {
    pub fn from名前(名前: ゲームオブジェクトの名前) -> Self {
        Self { 名前 }
    }

    pub fn 名前(&self) -> &ゲームオブジェクトの名前 {
        &self.名前
    }
}
