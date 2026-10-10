//! SPHの1流体粒子。

use super::error::粒子法流体の計算条件の生成Error;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 流体粒子 {
    位置: [f32; 3],
    速度: [f32; 3],
    質量: f32,
}

impl 流体粒子 {
    pub fn try_new(位置: [f32; 3], 速度: [f32; 3], 質量: f32) -> Result<Self, 粒子法流体の計算条件の生成Error> {
        if 位置.iter().any(|成分| !成分.is_finite()) {
            return Err(粒子法流体の計算条件の生成Error::粒子ベクトルが不正 { 項目: "位置" });
        }
        if 速度.iter().any(|成分| !成分.is_finite()) {
            return Err(粒子法流体の計算条件の生成Error::粒子ベクトルが不正 { 項目: "速度" });
        }
        if !質量.is_finite() || 質量 <= 0.0 {
            return Err(粒子法流体の計算条件の生成Error::粒子質量が不正 { 指定値: 質量 });
        }
        Ok(Self { 位置, 速度, 質量 })
    }

    pub fn 位置(&self) -> [f32; 3] {
        self.位置
    }
    pub fn 速度(&self) -> [f32; 3] {
        self.速度
    }
    pub fn 質量(&self) -> f32 {
        self.質量
    }

    pub(crate) fn with位置と速度(&self, 位置: [f32; 3], 速度: [f32; 3]) -> Self {
        Self { 位置, 速度, 質量: self.質量 }
    }
}
