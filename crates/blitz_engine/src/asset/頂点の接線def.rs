//! @explain 頂点の接線: 法線マップを貼るための、UVのU方向に沿った表面の向きと、従法線の掌の向きの組。

use blitz_math::{ローカル, 方向};

use super::掌の向きdef::従法線の向きKind;
use super::頂点の接線の生成error::頂点の接線の生成Error;

/// @explain @purpose w 成分の大きさが1から離れてよい幅。焼いたf32の丸めを受け入れ、明らかに壊れた値だけを拒む。`方向`の長さの許容差と同じ考え方で置く。
const 掌の向きの許容差: f32 = 1.0e-3;

/// @contract 構築後は値が変わらない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 頂点の接線 {
    向き: 方向<ローカル>,
    掌の向き: 従法線の向きKind,
}

impl 頂点の接線 {
    pub fn new(向き: 方向<ローカル>, 掌の向き: 従法線の向きKind) -> Self {
        Self { 向き, 掌の向き }
    }

    /// @external @contract @explain glTF と実行時形式の接線の並び(x・y・zの向きと、掌の向きの w 成分)から作る。外から読んだ接線を受け入れるときに使う。
    /// 単位長でない向きと、+1か-1から離れた w 成分を拒み、黙って正規化しない。
    pub fn try_from_xyzw配列(成分: [f32; 4]) -> Result<Self, 頂点の接線の生成Error> {
        let [x, y, z, w] = 成分;
        let 向き = 方向::try_new(x, y, z)?;
        let 掌の向き = if (w - 1.0).abs() <= 掌の向きの許容差 {
            従法線の向きKind::右手
        } else if (w + 1.0).abs() <= 掌の向きの許容差 {
            従法線の向きKind::左手
        } else {
            return Err(頂点の接線の生成Error::掌の向きが不正 { w });
        };
        Ok(Self { 向き, 掌の向き })
    }

    pub fn 向き(&self) -> 方向<ローカル> {
        self.向き
    }

    pub fn 掌の向き(&self) -> 従法線の向きKind {
        self.掌の向き
    }

    /// @explain @external glTF と実行時形式の接線の並び(x・y・zの向きと、掌の向きの符号の w 成分)。`try_from_xyzw配列` の逆であり、書き出しと GPU へ渡す境界で使う。
    pub fn 境界用xyzw配列(&self) -> [f32; 4] {
        let [x, y, z] = self.向き.境界用xyz配列();
        [x, y, z, self.掌の向き.符号()]
    }
}
