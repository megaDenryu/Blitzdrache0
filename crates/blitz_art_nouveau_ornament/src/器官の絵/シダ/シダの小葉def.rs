//! シダの小葉の局所の描き方。

use blitz_design::M不変Data;

use super::小葉の葉身と葉脈;
use crate::幾何::{ずれ, 幅と高さ, 角};
use crate::描く操作の列::描く操作の列;
use crate::植物::{器官の絵, 基準の長さ, 開き};
use crate::補間と乱数::{行き過ぎの量, 補間};

/// シダの小葉とは、軸から開く細長い小葉の絵のことである。
#[derive(Debug, Clone)]
pub struct シダの小葉 {
    長さ: f64,
    幅: f64,
    側: f64,
    金の混ざり: f64,
}

impl M不変Data for シダの小葉 {}

impl シダの小葉 {
    /// 基準に対する長さを横、幅を縦に指定し、軸の側(-1または1)を加えて絵を作る。
    pub const fn from寸法と側(寸法: 幅と高さ, 側: f64) -> Self {
        Self {
            長さ: 寸法.幅(),
            幅: 寸法.高さ(),
            側,
            金の混ざり: 0.0,
        }
    }

    /// 金の混ざりを設定した絵を返す。
    #[must_use]
    pub const fn with金の混ざり(self, 金の混ざり: f64) -> Self {
        Self { 金の混ざり, ..self }
    }

    pub(super) fn 器官内に描く(&self, 列: &mut 描く操作の列, 位置: ずれ, 向き: 角, 開き: f64) {
        self.calc形(1.0, 開き).描く(列, Some((位置, 向き)));
    }

    fn calc形(&self, 基準: f64, 開き: f64) -> 小葉の形 {
        let 長さ = self.長さ * 基準 * 補間::calc行き過ぎて戻る補間(開き, 行き過ぎの量::new(1.1));
        let 幅 = self.幅 * 基準 * 補間::値を割合に収める(開き).powf(0.78);
        let 開く回転 = 角::fromラジアン(self.側 * (1.0 - 補間::calc減速の補間(開き)) * 0.65);
        小葉の形 {
            開き,
            長さ,
            幅,
            開く回転,
            先の反り: self.側 * 長さ * 0.13,
            金の混ざり: self.金の混ざり,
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
    長さ: f64,
    幅: f64,
    開く回転: 角,
    先の反り: f64,
    金の混ざり: f64,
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
        小葉の葉身と葉脈::葉身を描く(列, self.長さ, self.幅, self.先の反り, self.金の混ざり);
        if self.長さ > 9.0 {
            小葉の葉身と葉脈::葉脈を描く(列, self.長さ, self.幅, self.先の反り);
        }
        列.状態を戻す();
    }
}
