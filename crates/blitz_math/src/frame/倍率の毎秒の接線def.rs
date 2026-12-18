//! @purpose 倍率の毎秒の接線。軸ごとの倍率の3成分の1秒あたりの変化率を、補間の式が区間ごとに受け取れる形で持つ。
//!
//! 位置の毎秒の接線と別の型にするのは、倍率が単位を持たない量であり、位置の接線(メートル毎秒)と取り違えて式へ渡す誤りを型で止めるためである。

use glam::Vec3;

use super::三成分の接線の生成error::三成分の接線の生成Error;

/// @contract 軸ごとの倍率の3成分の1秒あたりの変化率。構築後は値が変わらない。
/// 不変条件: 3成分がすべて有限である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 倍率の毎秒の接線 {
    成分: [f32; 3],
}

impl 倍率の毎秒の接線 {
    /// @contract x・y・z の順の配列から作る。非有限の成分を型付きエラーで拒む。
    pub fn try_from_xyz配列(成分: [f32; 3]) -> Result<Self, 三成分の接線の生成Error> {
        if let Some(添字) = 成分.iter().position(|値| !値.is_finite()) {
            return Err(三成分の接線の生成Error::非有限成分 { 添字 });
        }
        Ok(Self { 成分 })
    }

    /// @explain 変化しない接線。動きを止めるときと、一定の区間に使う。
    pub fn zero() -> Self {
        Self { 成分: [0.0; 3] }
    }

    /// @contract 境界向けの生値出口: x・y・zの順に並べた3成分。書き出した形を実行用の形へ写す処理が使う。
    pub fn 境界用xyz配列(&self) -> [f32; 3] {
        self.成分
    }

    pub(super) fn 内部ベクトル(&self) -> Vec3 {
        Vec3::from_array(self.成分)
    }
}
