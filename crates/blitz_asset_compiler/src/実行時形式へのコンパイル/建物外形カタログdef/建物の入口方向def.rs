//! @explain @purpose @contract 建物の入口が向く水平方向。建物の局所座標の東西成分と南北成分を、非有限でない値として保つ。
//!
//! 成分を私有にするのは、焼く前に作者が書いた値が非有限のまま実行時形式の書き出しまで届かないようにするためである。
//! 書き込み(JSON)の形は成分名 x と z の2欄のままであり、読み込みは同じ検査を通す。

use serde::{Deserialize, Serialize};

/// @explain 建物の入口方向の成分が非有限で、入口方向を作れなかった。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 建物の入口方向の生成Error {
    #[error("建物の入口方向のx成分が有限でない: {値}")]
    X成分が非有限 { 値: f32 },
    #[error("建物の入口方向のz成分が有限でない: {値}")]
    Z成分が非有限 { 値: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(try_from = "入口方向の欄")]
pub struct 建物の入口方向 {
    x: f32,
    z: f32,
}

impl 建物の入口方向 {
    /// @explain 建物の正面が南を向く入口方向。成分が定数で有限なので、検査を通さずに持つ。
    pub(crate) const 南向き: Self = Self { x: 0.0, z: 1.0 };

    /// @contract @purpose x成分を置き換えた値。非有限なら型付きエラーで拒む。x と z を同じ型の引数に並べず、取り違えを書けなくする。
    pub fn try_with_x(self, x: f32) -> Result<Self, 建物の入口方向の生成Error> {
        if !x.is_finite() {
            return Err(建物の入口方向の生成Error::X成分が非有限 { 値: x });
        }
        Ok(Self { x, ..self })
    }

    /// @contract z成分を置き換えた値。非有限なら型付きエラーで拒む。
    pub fn try_with_z(self, z: f32) -> Result<Self, 建物の入口方向の生成Error> {
        if !z.is_finite() {
            return Err(建物の入口方向の生成Error::Z成分が非有限 { 値: z });
        }
        Ok(Self { z, ..self })
    }

    pub fn x(&self) -> f32 {
        self.x
    }

    pub fn z(&self) -> f32 {
        self.z
    }
}

/// @contract JSON から読んだ2欄。検査を通す前の値なので、`建物の入口方向` を経由して初めて外へ出る。
#[derive(Deserialize)]
struct 入口方向の欄 {
    x: f32,
    z: f32,
}

impl TryFrom<入口方向の欄> for 建物の入口方向 {
    type Error = 建物の入口方向の生成Error;

    fn try_from(欄: 入口方向の欄) -> Result<Self, Self::Error> {
        Self::default().try_with_x(欄.x)?.try_with_z(欄.z)
    }
}
