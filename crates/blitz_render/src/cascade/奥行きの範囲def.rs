//! @explain @rejected @purpose 影を落とす奥行きの範囲。多段が距離区分へ分ける、カメラの位置から視線の向きへ測った奥行きの区間である。
//! 近と遠の2つのメートルを別々の引数で渡すと取り違えが型で止まらず、空の範囲でないかの確認も映し方ごとに重複するため、確認付きの1つの型にする。

use blitz_math::メートル;

use super::{距離区分の境界数, 距離区分数};
use crate::error::多段の計算Error;

/// @contract 不変条件: 近と遠は有限であり、遠は近より奥にある。
#[derive(Debug, Clone, Copy)]
pub(crate) struct 奥行きの範囲 {
    近: メートル,
    遠: メートル,
}

impl 奥行きの範囲 {
    pub(crate) fn try_new(近: メートル, 遠: メートル) -> Result<Self, 多段の計算Error> {
        if !(近.値().is_finite() && 遠.値().is_finite()) || 遠.値() <= 近.値() {
            return Err(多段の計算Error::影を落とす奥行きの範囲不正);
        }
        Ok(Self { 近, 遠 })
    }

    pub(super) fn 近(self) -> メートル {
        self.近
    }

    pub(super) fn 遠(self) -> メートル {
        self.遠
    }

    /// @explain @proof 範囲を距離区分数で一様に分けた境界。境界 i は 近 + (遠 - 近) × (i + 1) / 距離区分数 である。
    pub(super) fn calc一様な分割深度(self) -> [メートル; 距離区分の境界数] {
        let 近 = self.近.値();
        let 遠 = self.遠.値();
        std::array::from_fn(|添字| メートル::new(近 + (遠 - 近) * calc境界の割合(添字)))
    }
}

/// @explain 境界 i が範囲の近側からどれだけの割合の位置にあるか((i + 1) / 距離区分数)。
pub(super) fn calc境界の割合(添字: usize) -> f32 {
    to実数(添字 + 1) / to実数(距離区分数)
}

/// @contract 距離区分の数と添字は距離区分数(4)以下であり、u8 に必ず収まる。収まらないなら距離区分数の定数が壊れている。
fn to実数(個数: usize) -> f32 {
    let 変換値 = u8::try_from(個数).unwrap_or_else(|_| panic!("距離区分の添字 {個数} が u8 に収まらない(距離区分数は4であり、不変条件が破れている)"));
    f32::from(変換値)
}
