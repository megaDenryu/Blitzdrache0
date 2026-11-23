//! 合成するときにシェイプキーの変位に掛ける強さ。
use blitz_design::{MValueObject, M不変Data};

/// シェイプキーの強さとは、変位に掛ける零以上一以下の有限な倍率のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct シェイプキーの強さ(f32);
impl M不変Data for シェイプキーの強さ {}
impl MValueObject for シェイプキーの強さ {}
// 値はいつも有限で NaN を持たないので、等しさは反射律を満たす。画面が、仮の強さを形を作り直す鍵の一部として比べるために使う。
impl Eq for シェイプキーの強さ {}
/// 強さの値が零以上一以下の有限な数でない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("シェイプキーの強さには0以上1以下の有限な値が要る")]
pub struct シェイプキーの強さの生成Error;
impl M不変Data for シェイプキーの強さの生成Error {}
impl MValueObject for シェイプキーの強さの生成Error {}
impl シェイプキーの強さ {
    // 足したばかりのシェイプキーの強さ。
    pub(crate) const fn zero() -> Self {
        Self(0.0)
    }

    // 強さの上限。編集するシェイプキーだけを当てた形で、そのシェイプキーに掛ける。
    pub(crate) const fn 上限() -> Self {
        Self(1.0)
    }

    /// 範囲外の値を丸めずに断る。
    pub fn try_from値(値: f32) -> Result<Self, シェイプキーの強さの生成Error> {
        if (0.0..=1.0).contains(&値) { Ok(Self(値)) } else { Err(シェイプキーの強さの生成Error) }
    }

    pub(super) fn 零か(self) -> bool {
        self.0 == 0.0
    }

    /// 合成に使う倍率。
    pub fn 値(self) -> f32 {
        self.0
    }
}
