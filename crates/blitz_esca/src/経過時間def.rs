//! @explain @contract @purpose 状態遷移に与える経過時間。有限かつ0以上を不変条件に持つ値オブジェクトであり、負の値や NaN・無限大で現在地を汚さないために置く。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::秒;

/// @explain @contract 状態遷移関数へ渡す、有限かつ0以上の経過時間。`new` を通らずには作れない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 経過時間(秒);

impl M不変Data for 経過時間 {}
impl MValueObject for 経過時間 {}

impl 経過時間 {
    /// @explain @contract 値が有限かつ0以上であることを確認して経過時間を作る。
    pub fn new(値: 秒) -> Result<Self, 経過時間の生成Error> {
        let 生値 = 値.値();
        if !生値.is_finite() || 生値 < 0.0 {
            return Err(経過時間の生成Error::有限な0以上の数値でない { 値 });
        }
        Ok(Self(値))
    }

    pub fn 秒(&self) -> 秒 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 経過時間の生成Error {
    #[error("経過時間{値:?}が有限な0以上の数値でない(経過時間は有限かつ0以上でなければならない)")]
    有限な0以上の数値でない { 値: 秒 },
}

impl M不変Data for 経過時間の生成Error {}
impl MValueObject for 経過時間の生成Error {}
