//! 建物の入口が向く水平方向。建物の局所座標の東西成分と南北成分を、非有限でない値として保つ。
//!
//! 成分を私有にするのは、焼く前に作者が書いた値が非有限のまま実行時形式の書き出しまで届かないようにするためである。
//! 書き込み(JSON)の形は成分名 x と z の2欄のままであり、読み込みは同じ検査を通す。

use serde::{Deserialize, Serialize};

/// 建物の入口方向の成分が非有限で、入口方向を作れなかった。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 建物の入口方向の生成Error {
    #[error("建物の入口方向のx成分が有限でない: {値}")]
    x成分が非有限 { 値: f32 },
    #[error("建物の入口方向のz成分が有限でない: {値}")]
    z成分が非有限 { 値: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "入口方向の欄")]
pub struct 建物の入口方向 {
    x: f32,
    z: f32,
}

impl 建物の入口方向 {
    pub fn try_new(x: f32, z: f32) -> Result<Self, 建物の入口方向の生成Error> {
        if !x.is_finite() {
            return Err(建物の入口方向の生成Error::x成分が非有限 { 値: x });
        }
        if !z.is_finite() {
            return Err(建物の入口方向の生成Error::z成分が非有限 { 値: z });
        }
        Ok(Self { x, z })
    }

    pub fn x(&self) -> f32 {
        self.x
    }

    pub fn z(&self) -> f32 {
        self.z
    }
}

/// JSON から読んだ2欄。検査を通す前の値なので、`建物の入口方向` を経由して初めて外へ出る。
#[derive(Deserialize)]
struct 入口方向の欄 {
    x: f32,
    z: f32,
}

impl TryFrom<入口方向の欄> for 建物の入口方向 {
    type Error = 建物の入口方向の生成Error;

    fn try_from(欄: 入口方向の欄) -> Result<Self, Self::Error> {
        Self::try_new(欄.x, 欄.z)
    }
}
