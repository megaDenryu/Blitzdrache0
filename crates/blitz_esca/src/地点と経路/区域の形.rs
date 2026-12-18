//! @see @explain @contract @purpose 区域。地面を上から見た多角形であり、地点が世界のどの範囲かを表す。ステージを作る人が1つずつ描く(2026-09-26 オーナー裁定)。
//! 区域の境目は、越えられない地形(川・崖・城壁・山並み)に沿って描き、開けた野原でつながる場所は同じ区域にする。境目を越えられるのは経路の通り口だけである。
//! 区域は自己交差せず、頂点が反時計回りに並び、頂点が3つ以上の単純多角形であることを不変条件に持ち、指定(`区域Parameter`)を検査して初めて得られる。
//! 多角形の計算は仕組みの層(`平面の幾何`)に置き、この型はそれを包んでEscaの語彙で呼ぶ(設計正本 4.3)。

use blitz_design::{MParameter, MValueObject, M不変Data};
use blitz_math::{メートル, 大域メートル};

use crate::平面の幾何::多角形::{単純多角形, 単純多角形の生成Error};
use crate::平面の幾何::点と線分::平面の点;

/// @explain 区域の頂点1つ。東と北をメートルで持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 区域の頂点 {
    東: メートル,
    北: メートル,
}

impl M不変Data for 区域の頂点 {}
impl MValueObject for 区域の頂点 {}

/// @explain @contract 区域を作るための指定。頂点を北を上に見て反時計回りに並べる。検査を通ると区域になる。
#[derive(Debug, Clone, PartialEq)]
pub struct 区域Parameter {
    頂点一覧: Vec<区域の頂点>,
}

impl M不変Data for 区域Parameter {}
impl MParameter for 区域Parameter {}
impl MValueObject for 区域Parameter {}

impl 区域Parameter {
    pub fn new(頂点一覧: Vec<区域の頂点>) -> Self {
        Self { 頂点一覧 }
    }

    pub fn 頂点一覧(&self) -> &[区域の頂点] {
        &self.頂点一覧
    }

    /// @explain 頂点一覧が単純多角形であることを確認して区域を作る。
    pub fn try_into区域(self) -> Result<区域, 単純多角形の生成Error> {
        let 頂点一覧 = self.頂点一覧.iter().map(区域の頂点::to平面の点).collect();
        Ok(区域 {
            多角形: 単純多角形::try_from頂点一覧(頂点一覧)?,
        })
    }
}

impl 区域の頂点 {
    pub fn new(東: メートル, 北: メートル) -> Self {
        Self { 東, 北 }
    }

    pub fn 東(&self) -> メートル {
        self.東
    }

    pub fn 北(&self) -> メートル {
        self.北
    }

    fn to平面の点(&self) -> 平面の点 {
        平面の点 {
            東: 大域メートル::fromメートル(self.東),
            北: 大域メートル::fromメートル(self.北),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct 区域 {
    多角形: 単純多角形,
}

impl M不変Data for 区域 {}
impl MValueObject for 区域 {}

impl 区域 {
    pub fn 多角形(&self) -> &単純多角形 {
        &self.多角形
    }
}
