//! ラグランジュ乗数を伸ばすときに掛ける、有限の無次元の比。範囲は持たず、符号は任意である(摩擦の接線の向きの成分は負になる)。
//! 非有限の比を生成の1か所で拒むため、比を掛ける演算は失敗しない。

use std::num::NonZeroU16;

use thiserror::Error;

/// 有限の無次元の比。生成が有限であることを保証する。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct 有限の比(f32);

impl 有限の比 {
    /// 非数と無限大を型付きエラーで拒む。
    pub fn try_new(値: f32) -> Result<Self, 有限の比の生成Error> {
        if !値.is_finite() {
            return Err(有限の比の生成Error::比が非有限 { 指定値: 値 });
        }
        Ok(Self(値))
    }

    /// 掛けても値を変えない比(1)。
    pub fn 等倍() -> Self {
        Self(1.0)
    }

    /// 正の整数の逆数 1/n。nが1以上65535以下なので、逆数は必ず有限である。
    pub fn from正の整数の逆数(n: NonZeroU16) -> Self {
        Self(1.0 / f32::from(n.get()))
    }

    /// 境界向けの生値取り出し。
    pub fn 値(&self) -> f32 {
        self.0
    }
}

/// 有限の比の生成が拒む入力。
#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum 有限の比の生成Error {
    #[error("比が有限でない(指定値: {指定値})")]
    比が非有限 { 指定値: f32 },
}
