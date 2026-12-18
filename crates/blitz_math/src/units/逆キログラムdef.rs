//! @purpose @contract 逆質量の単位型。XPBDの拘束が自由度の重みとして使う量であり、コンプライアンスを刻み幅の2乗で割った量も同じ次元を持つ。
//! 0を許すのは、固定した自由度を解法の内部で重み0として扱うためである(質量の正本を0で表す意味ではない)。

use std::ops::Add;

use super::質量の生成error::{try_質量の量として検査する, 質量の生成Error};

/// @contract 毎キログラム単位の逆質量。生値の取り出しは境界(GPU・外部API)専用と明示する。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct 逆キログラム(f32);

impl 逆キログラム {
    /// @contract 負と非有限を型付きエラーで拒む。0は許す。
    pub fn try_new(値: f32) -> Result<Self, 質量の生成Error> {
        try_質量の量として検査する(値).map(Self)
    }

    /// @explain 動かせない自由度の重み。
    pub fn 零() -> Self {
        Self(0.0)
    }

    pub fn 零か(&self) -> bool {
        self.0 == 0.0
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}

impl Add for 逆キログラム {
    type Output = Self;
    fn add(self, 右辺: Self) -> Self {
        Self(self.0 + 右辺.0)
    }
}
