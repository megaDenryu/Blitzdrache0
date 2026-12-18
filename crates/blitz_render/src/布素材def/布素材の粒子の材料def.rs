//! @explain 布素材の粒子の材料: 布素材の生成関数が受け取る、粒子の部分の検証前の値の組。検証は`布素材の粒子::try_new`が行う。

use blitz_design::M不変Data;

/// @explain @coupled 粒子バイト列と一辺粒子数の組。バイト列のレイアウトの契約は`blitz_sim::gpuレイアウト`の書き手に従う。
#[derive(Debug, Clone)]
pub struct 布素材の粒子の材料 {
    バイト列: Vec<u8>, // 粒子1件32バイト(位置xyz・逆質量・速度xyz・予備)
    一辺粒子数: u32,
}

impl 布素材の粒子の材料 {
    pub fn from粒子バイト列と一辺粒子数(粒子バイト列: Vec<u8>, 一辺粒子数: u32) -> Self {
        Self {
            バイト列: 粒子バイト列, 一辺粒子数
        }
    }

    /// @explain 検証へ中身を移す。順に粒子バイト列と一辺粒子数である。
    pub(super) fn into粒子バイト列と一辺粒子数(self) -> (Vec<u8>, u32) {
        (self.バイト列, self.一辺粒子数)
    }
}

impl M不変Data for 布素材の粒子の材料 {}
