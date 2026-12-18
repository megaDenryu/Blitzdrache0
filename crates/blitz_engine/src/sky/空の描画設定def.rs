//! @explain @see 空を描くときだけ要る設定。時刻では決まらず、シーンが構築時に選ぶ。
//! 既定値とその根拠は`default`が持つ。

#[path = "空の描画設定def/default.rs"]
mod default;

use blitz_math::{メートル, ラジアン};

use super::{天空状態の計算Error, 放射輝度色};

/// @explain 空パスが要る設定。太陽方向のような時刻から決まる値は含まない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 空の描画設定 {
    夜空放射輝度: 放射輝度色,
    太陽円盤放射輝度: 放射輝度色,
    太陽円盤角半径: ラジアン,
    観測高度: メートル,
    太陽放射照度: f32,
}

impl 空の描画設定 {
    pub fn try_new(夜空放射輝度: 放射輝度色, 太陽円盤放射輝度: 放射輝度色, 太陽円盤角半径: ラジアン, 観測高度: メートル, 太陽放射照度: f32) -> Result<Self, 天空状態の計算Error> {
        let 半径 = 太陽円盤角半径.値();
        if !半径.is_finite() || 半径 <= 0.0 || 半径 >= std::f32::consts::FRAC_PI_2 {
            return Err(天空状態の計算Error::値域外("太陽円盤角半径", 半径));
        }
        if !観測高度.値().is_finite() || 観測高度.値() < 0.0 {
            return Err(天空状態の計算Error::値域外("観測高度", 観測高度.値()));
        }
        if !太陽放射照度.is_finite() || 太陽放射照度 <= 0.0 {
            return Err(天空状態の計算Error::値域外("太陽放射照度", 太陽放射照度));
        }
        Ok(Self {
            夜空放射輝度,
            太陽円盤放射輝度,
            太陽円盤角半径,
            観測高度,
            太陽放射照度,
        })
    }

    pub fn 夜空放射輝度(&self) -> 放射輝度色 {
        self.夜空放射輝度
    }

    pub fn 太陽円盤放射輝度(&self) -> 放射輝度色 {
        self.太陽円盤放射輝度
    }

    /// @explain @contract 太陽円盤放射輝度だけを差し替えた設定。生成は円盤の放射輝度に放射輝度色の不変条件のほか何も課さないため失敗しない。
    #[must_use]
    pub fn 太陽円盤放射輝度を差し替えた(self, 太陽円盤放射輝度: 放射輝度色) -> Self {
        Self { 太陽円盤放射輝度, ..self }
    }

    pub fn 太陽円盤角半径(&self) -> ラジアン {
        self.太陽円盤角半径
    }

    /// @explain スカイビューのベイク済み画像を焼く観測点の、地表からの高さ。
    pub fn 観測高度(&self) -> メートル {
        self.観測高度
    }

    /// @explain 大気のベイク済み画像方式が空の放射輝度へ掛ける太陽の放射照度の尺度。
    pub fn 太陽放射照度(&self) -> f32 {
        self.太陽放射照度
    }
}
