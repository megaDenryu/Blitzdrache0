//! @explain そのフレームの最終の露出倍率。明るさの圧縮が、光のにじみを足した線形の色へ掛ける倍率である。
//! 自動露出を使う構成では、基準の倍率へ芸術的バイアスと自動の補正段を2の冪として掛けた後の値であり、この層はその合成を知らない。

use super::error::明るさの圧縮の計算Error;

/// @explain @contract そのフレームの最終の露出倍率。
/// 不変条件: 有限かつ0以上である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 最終露出倍率 {
    値: f32,
}

impl 最終露出倍率 {
    pub fn try_new(値: f32) -> Result<Self, 明るさの圧縮の計算Error> {
        if !値.is_finite() || 値 < 0.0 {
            return Err(明るさの圧縮の計算Error::値域外("最終露出倍率", 値));
        }
        Ok(Self { 値 })
    }

    pub fn 値(self) -> f32 {
        self.値
    }
}
