//! @explain 放射輝度をRGBの3成分で表す色。

use super::天空状態の計算Error;

/// @explain @contract @purpose 光がどれだけの強さでその向きから来るかを表すRGBの3成分。
/// 不変条件: 3成分とも有限かつ0以上である。0以上に限るのは、負の放射輝度が物理的にも描画的にも意味を持たないためである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 放射輝度色 {
    成分: [f32; 3],
}

impl 放射輝度色 {
    pub fn try_new(赤: f32, 緑: f32, 青: f32) -> Result<Self, 天空状態の計算Error> {
        let 成分 = [赤, 緑, 青];
        for 値 in 成分 {
            if !値.is_finite() || 値 < 0.0 {
                return Err(天空状態の計算Error::値域外("放射輝度色", 値));
            }
        }
        Ok(Self { 成分 })
    }

    /// @explain @contract 3成分とも0の放射輝度。光が来ないことを表し、不変条件を定義から満たすため失敗しない。
    pub fn 黒() -> Self {
        Self { 成分: [0.0; 3] }
    }

    pub fn 成分(&self) -> [f32; 3] {
        self.成分
    }
}
