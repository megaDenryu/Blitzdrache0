//! 粒子: 布シミュレーションの1質点。

use blitz_math::{メートル, ワールド, 位置};
use thiserror::Error;

/// 粒子の生成が拒む入力。位置の成分と逆質量は有限でなければならない。
#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum 粒子の生成Error {
    #[error("粒子の位置の成分{成分の番号}が有限でない(指定値: {指定値})")]
    位置の成分が非有限 { 成分の番号: usize, 指定値: f32 },
    #[error("粒子の逆質量が有限でない(指定値: {指定値})")]
    逆質量が非有限 { 指定値: f32 },
}

/// 位置と逆質量(質量の逆数)。布データ生成時は全粒子が均等質量で可動(逆質量>0)を持つ。
/// 逆質量は質量特性であり、固定・アタッチ・掴むは目標拘束の着脱で表す(判断6)。逆質量を0へ書き換える経路は無い。
/// 位置の成分と逆質量はいつも有限であり、値は作った後に変わらない(変えた値は`try_with位置`・`try_with逆質量`が新しい粒子として返す)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 粒子 {
    位置: [f32; 3],
    逆質量: f32,
}

impl 粒子 {
    pub fn try_new(位置: [f32; 3], 逆質量: f32) -> Result<Self, 粒子の生成Error> {
        for (成分の番号, 成分) in 位置.iter().enumerate() {
            if !成分.is_finite() {
                return Err(粒子の生成Error::位置の成分が非有限 { 成分の番号, 指定値: *成分 });
            }
        }
        if !逆質量.is_finite() {
            return Err(粒子の生成Error::逆質量が非有限 { 指定値: 逆質量 });
        }
        Ok(Self { 位置, 逆質量 })
    }

    /// 位置だけを替えた粒子を返す。
    pub fn try_with位置(&self, 位置: [f32; 3]) -> Result<Self, 粒子の生成Error> {
        Self::try_new(位置, self.逆質量)
    }

    /// 逆質量だけを替えた粒子を返す。
    pub fn try_with逆質量(&self, 逆質量: f32) -> Result<Self, 粒子の生成Error> {
        Self::try_new(self.位置, 逆質量)
    }

    /// 境界向けの生値。GPUのバイト列へ書く側と、位置を作り直す側が読む。
    pub fn 位置(&self) -> [f32; 3] {
        self.位置
    }

    /// 境界向けの生値。
    pub fn 逆質量(&self) -> f32 {
        self.逆質量
    }

    /// 生の3成分を座標系つきの位置へ包む。布の生値を型へ包み直す境界の1つである。
    pub fn ワールド位置(&self) -> 位置<ワールド> {
        位置::new(メートル::new(self.位置[0]), メートル::new(self.位置[1]), メートル::new(self.位置[2]))
    }
}
