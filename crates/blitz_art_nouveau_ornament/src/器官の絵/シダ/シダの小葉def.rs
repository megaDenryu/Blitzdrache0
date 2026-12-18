//! @explain シダの小葉を局所の座標で描く。

use blitz_design::M不変Data;

use super::小葉の葉身と葉脈;
use crate::器官の絵::{器官の寸法, 左右};
use crate::幾何::{ずれ, 角};
use crate::描く操作の列::描く操作の列;
use crate::植物::{器官の絵, 基準の長さ, 開き};
use crate::補間と乱数::{行き過ぎの量, 補間};

/// @explain シダの小葉とは、軸から開く細長い小葉の絵のことである。
#[derive(Debug, Clone)]
pub struct シダの小葉 {
    寸法: 器官の寸法,
    側: 左右,
    金色の割合: f64,
}

impl M不変Data for シダの小葉 {}

impl シダの小葉 {
    /// @explain 基準に対する長さと幅、および軸のどちら側に付くかを指定して絵を作る。
    pub const fn from寸法と側(寸法: 器官の寸法, 側: 左右) -> Self {
        Self { 寸法, 側, 金色の割合: 0.0 }
    }

    #[must_use]
    pub const fn with金色の割合(self, 金色の割合: f64) -> Self {
        Self { 金色の割合, ..self }
    }

    pub(super) fn 位置と向きを決めて描く(&self, 列: &mut 描く操作の列, 位置: ずれ, 向き: 角, 開き: f64) {
        self.calc形(1.0, 開き).描く(列, Some((位置, 向き)));
    }

    fn calc形(&self, 基準: f64, 開き: f64) -> 小葉の形 {
        let 長さ = self.寸法.長さ() * 基準 * 補間::calc行き過ぎて戻る補間(開き, 行き過ぎの量::from値(1.1));
        let 幅 = self.寸法.幅() * 基準 * 補間::値を割合に収める(開き).powf(0.78);
        let 開く回転 = 角::fromラジアン(self.側.符号() * (1.0 - 補間::calc減速の補間(開き)) * 0.65);
        小葉の形 {
            開き,
            寸法: 器官の寸法::from長さ(長さ).with幅(幅),
            開く回転,
            先の反り: self.側.符号() * 長さ * 0.13,
            金色の割合: self.金色の割合,
        }
    }
}

impl 器官の絵 for シダの小葉 {
    fn 層(&self) -> u32 {
        1
    }

    fn 描く(&self, 列: &mut 描く操作の列, 開き: 開き, 基準: 基準の長さ) {
        self.calc形(基準.値(), 開き.値()).描く(列, None);
    }
}

#[derive(Clone)]
struct 小葉の形 {
    開き: f64,
    寸法: 器官の寸法,
    開く回転: 角,
    先の反り: f64,
    金色の割合: f64,
}

impl M不変Data for 小葉の形 {}

impl 小葉の形 {
    fn 描く(&self, 列: &mut 描く操作の列, 置く変換: Option<(ずれ, 角)>) {
        if self.開き <= 0.01 {
            return;
        }
        列.状態を積む();
        let 回転 = if let Some((位置, 向き)) = 置く変換 {
            列.平行移動する(位置);
            向き + self.開く回転
        } else {
            self.開く回転
        };
        列.回転する(回転);
        小葉の葉身と葉脈::葉身を描く(列, self.寸法, self.先の反り, self.金色の割合);
        if self.寸法.長さ() > 9.0 {
            小葉の葉身と葉脈::葉脈を描く(列, self.寸法, self.先の反り);
        }
        列.状態を戻す();
    }
}
