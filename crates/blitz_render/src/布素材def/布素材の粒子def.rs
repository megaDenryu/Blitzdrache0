//! @explain 布素材のうち粒子の部分。一辺の粒子数から粒子数を決め、粒子バイト列の長さと全粒子の逆質量が正の有限であることを生成で確認する。

#[path = "布素材の粒子def/逆質量の確認.rs"]
mod 逆質量の確認;

use super::error::布素材の生成Error;
use super::布素材の粒子の材料def::布素材の粒子の材料;
use super::長さと添字の確認::check長さ;

/// @contract 布1枚の全粒子のデータ。粒子数は一辺粒子数の2乗であり、粒子バイト列は粒子数ぶんの粒子を持つ。
#[derive(Debug, Clone)]
pub(crate) struct 布素材の粒子 {
    バイト列: Vec<u8>, // 粒子1件32バイト(位置xyz・逆質量・速度xyz・予備)
    粒子数: u32,
    一辺粒子数: u32,
}

impl 布素材の粒子 {
    /// @explain 一辺粒子数が2以上であること、バイト列の長さ、逆質量をこの順に確認する。
    pub(super) fn try_new(材料: 布素材の粒子の材料) -> Result<Self, 布素材の生成Error> {
        let (バイト列, 一辺粒子数) = 材料.into粒子バイト列と一辺粒子数();
        if 一辺粒子数 < 2 {
            return Err(布素材の生成Error::一辺粒子数不足(一辺粒子数));
        }
        let 粒子数 = 一辺粒子数 * 一辺粒子数;
        let 粒子数usize = usize::try_from(粒子数).unwrap_or_else(|_| panic!("粒子数がusizeに収まらない"));
        check長さ("粒子バイト列", バイト列.len(), 粒子数usize * 逆質量の確認::粒子1件のバイト数)?;
        逆質量の確認::check逆質量(&バイト列)?;
        Ok(Self { バイト列, 粒子数, 一辺粒子数 })
    }

    pub(crate) fn バイト列(&self) -> &[u8] {
        &self.バイト列
    }

    pub(crate) fn 粒子数(&self) -> u32 {
        self.粒子数
    }

    pub(crate) fn 一辺粒子数(&self) -> u32 {
        self.一辺粒子数
    }
}
