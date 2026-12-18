//! @purpose @explain 目標中間灰: 切り詰めた対数輝度の平均をここへ写すという、自動露出の狙いを表す明るさ。

use super::{対数輝度, 正の相対輝度, 自動露出の計算Error};

/// @external @purpose 既定の線形輝度。写真で基準の反射面に使う18パーセントグレー(反射率18パーセントの面)の値であり、
/// 中庸な明るさの被写体の平均がここへ来ることを狙う値として広く使われている。
/// 最終的な値はGPUへ繋いだ後のオーナーの絵の目視で裁定する。
const 既定の線形輝度: f32 = 0.18;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct 目標中間灰(正の相対輝度);

impl Default for 目標中間灰 {
    /// @contract 定数から作るため、ここでの失敗は定数が不正であることを意味する(プログラムのバグ)。
    fn default() -> Self {
        Self::try_new(既定の線形輝度).unwrap_or_else(|エラー| panic!("目標中間灰の既定値が不正だった: {エラー}"))
    }
}

impl 目標中間灰 {
    pub fn try_new(線形輝度: f32) -> Result<Self, 自動露出の計算Error> {
        Ok(Self(正の相対輝度::try_new(線形輝度)?))
    }

    pub fn 相対輝度(&self) -> 正の相対輝度 {
        self.0
    }

    /// @explain 平均と同じ目盛で比べるための対数輝度。線形0.18は約-2.474EVである。
    pub fn 対数輝度で表す(&self) -> 対数輝度 {
        self.0.対数輝度で表す()
    }
}
