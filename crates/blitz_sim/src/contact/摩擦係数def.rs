//! @explain @purpose @see 摩擦係数: 接線方向の抵抗の限界を法線反力に対する比で表す無次元の量(判断15)。静止と動の区別は表面物性の欄の名前が担い、
//! 値の型は1つである(どちらも同じ値域を持ち、同じ既定則で混ざるため)。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断15: 接触物性は両表面の物性から混合則で決め、既定則と材質対の上書き表を持つ」

use super::接触物性の生成error::接触物性の生成Error;
use crate::xpbd::{ラグランジュ乗数, 倍率};

/// @contract @external 0以上の有限の無次元量。上限は置かない(1を超える摩擦は実在する)。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct 摩擦係数(f32);

impl 摩擦係数 {
    /// @contract 負と非有限を型付きエラーで拒む。0は摩擦の無い表面として許す。
    pub fn try_new(値: f32) -> Result<Self, 接触物性の生成Error> {
        if !値.is_finite() || 値 < 0.0 {
            return Err(接触物性の生成Error::摩擦係数が値域の外 { 値 });
        }
        Ok(Self(値))
    }

    /// @explain 摩擦の無い表面。
    pub fn 零() -> Self {
        Self(0.0)
    }

    /// @rejected @explain @purpose 既定則が2つの表面の摩擦を混ぜる規則である相乗平均 √(μ₁ μ₂)。0との混合が0になり、引数の順で結果が変わらない。
    /// 積を先に取ると有限の2値でもあふれて無限大になり不変条件が破れるため、平方根どうしを掛ける(どちらも√f32::MAX以下なので積は有限である)。
    #[must_use]
    pub fn calc相乗平均(self, 相手: Self) -> Self {
        Self(self.0.sqrt() * 相手.0.sqrt())
    }

    /// @explain 法線のラグランジュ乗数へこの係数を掛けた接線の乗数の限界 μ λ_n。静止摩擦のクーロン円錐の半径(判断13)と、
    /// 動摩擦の衝撃の上限の材料(判断14)がこの1つの式である。
    pub fn 法線の乗数へ掛けた接線の乗数の限界(&self, 法線のラグランジュ乗数: ラグランジュ乗数) -> ラグランジュ乗数 {
        法線のラグランジュ乗数.倍率を掛ける(self.to倍率())
    }

    /// @contract 乗数へ掛ける倍率としての値。生成と相乗平均が有限を保つため、変換は失敗しない。
    pub fn to倍率(&self) -> 倍率 {
        倍率::try_new(self.0).unwrap_or_else(|エラー| panic!("摩擦係数は有限である不変条件が破れた: {エラー}"))
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}
