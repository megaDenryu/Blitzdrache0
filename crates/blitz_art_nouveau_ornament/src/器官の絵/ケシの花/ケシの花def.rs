//! @explain ケシの花を局所の座標で描く。

use blitz_design::M不変Data;

use super::{花弁, 蕾};
use crate::器官の絵::calc上限を掛けた開き;
use crate::幾何::角;
use crate::描く操作の列::描く操作の列;
use crate::植物::{器官の絵, 基準の長さ, 開き};
use crate::補間と乱数::補間;

/// @explain ケシの花とは、毛のある蕾から縮れた花弁が開く花の絵のことである。
#[derive(Debug, Clone)]
pub struct ケシの花 {
    大きさ: f64,
    開きの上限: Option<開き>,
}

impl M不変Data for ケシの花 {}

impl ケシの花 {
    /// @explain 基準に対する大きさの割合から絵を作る。
    pub const fn from大きさ(大きさ: f64) -> Self {
        Self { 大きさ, 開きの上限: None }
    }

    /// @explain 満開のときの開きの上限を決めた絵を返す。
    #[must_use]
    pub const fn with開きの上限(self, 開きの上限: 開き) -> Self {
        Self {
            開きの上限: Some(開きの上限), ..self
        }
    }
}

impl 器官の絵 for ケシの花 {
    fn 層(&self) -> u32 {
        3
    }

    fn 描く(&self, 列: &mut 描く操作の列, 開き: 開き, 基準: 基準の長さ) {
        let 大きさ = self.大きさ * 基準.値();
        let 開き = calc上限を掛けた開き(開き, self.開きの上限);
        列.状態を積む();
        let 蕾の育ち具合 = 補間::calc減速の補間(開き / 0.3);
        let 起き上がり = 補間::calc減速の補間((開き - 0.2) / 0.2);
        列.回転する(角::fromラジアン((1.0 - 起き上がり) * 2.4));
        let 咲き具合 = 補間::値を割合に収める((開き - 0.38) / 0.62);
        if 咲き具合 > 0.0 {
            花弁::開いた花を描く(列, 大きさ, 咲き具合);
        }
        let 割れ具合 = 補間::値を割合に収める((開き - 0.36) / 0.2);
        if 割れ具合 < 1.0 {
            蕾::描く(
                列,
                大きさ,
                蕾::蕾の開き方 {
                    育ち具合: 蕾の育ち具合, 割れ具合
                },
            );
        }
        列.状態を戻す();
    }
}
