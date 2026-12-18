//! @explain @contract チャンク目録が世界ごとに1つ持つ、正で有限なチャンク一辺。

use blitz_math::大域メートル;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct チャンク一辺(f32);

impl チャンク一辺 {
    pub fn try_new(メートル: f32) -> Result<Self, チャンク一辺の生成Error> {
        if !メートル.is_finite() || メートル <= 0.0 {
            return Err(チャンク一辺の生成Error::正の有限値でない(メートル));
        }
        Ok(Self(メートル))
    }

    pub fn f32値(self) -> f32 {
        self.0
    }

    pub fn to大域メートル(self) -> 大域メートル {
        大域メートル::new(f64::from(self.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum チャンク一辺の生成Error {
    #[error("チャンク一辺は正の有限メートルでなければならない: {0}")]
    正の有限値でない(f32),
}
