//! 布素材の粒子の材料: 布素材の生成の口が受け取る、粒子の部分の検証前の値の組。検証は`布素材の粒子::try_new`が行う。

use blitz_design::{MParameter, M不変Data};

/// 粒子バイト列と一辺粒子数の組。バイト列のレイアウトの契約は`blitz_sim::gpuレイアウト`の書き手に従う。
#[derive(Debug, Clone)]
pub struct 布素材の粒子の材料 {
    pub(super) バイト列: Vec<u8>, // 粒子1件32バイト(位置xyz・逆質量・速度xyz・予備)
    pub(super) 一辺粒子数: u32,
}

impl 布素材の粒子の材料 {
    pub fn new(粒子バイト列: Vec<u8>, 一辺粒子数: u32) -> Self {
        Self {
            バイト列: 粒子バイト列, 一辺粒子数
        }
    }
}

impl M不変Data for 布素材の粒子の材料 {}
impl MParameter for 布素材の粒子の材料 {}
