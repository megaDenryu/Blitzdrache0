//! @explain @contract @purpose 布の速度減衰。仕上げが1つの物理刻みごとに速度へ掛ける無次元の比であり、0以上1以下だけを持つ。
//! 1を超える比は刻みごとに速度を増やして布を発散させ、負の比は刻みごとに速度の向きを裏返す。どちらも減衰として意味を持たないため、生成の1か所で拒む。
//! 比は刻み1本あたりの値であり、同じ比でも刻み幅を変えると1秒あたりの減衰は変わる。

use thiserror::Error;

/// @contract @explain 0以上1以下の有限の速度減衰。0は刻みごとに速度を全部消し、1は速度を減らさない。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct 速度減衰係数(f32);

impl 速度減衰係数 {
    /// @contract 非有限の値と、0未満か1を超える値を型付きエラーで拒む。
    pub fn try_new(比: f32) -> Result<Self, 速度減衰係数の生成Error> {
        if !比.is_finite() {
            return Err(速度減衰係数の生成Error::非有限 { 指定値: 比 });
        }
        if !(0.0..=1.0).contains(&比) {
            return Err(速度減衰係数の生成Error::値が0以上1以下でない { 指定値: 比 });
        }
        Ok(Self(比))
    }

    pub fn 値(&self) -> f32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum 速度減衰係数の生成Error {
    #[error("速度減衰が有限でない(指定値: {指定値})")]
    非有限 { 指定値: f32 },
    #[error("速度減衰は0以上1以下でなければならない(指定値: {指定値})")]
    値が0以上1以下でない { 指定値: f32 },
}
