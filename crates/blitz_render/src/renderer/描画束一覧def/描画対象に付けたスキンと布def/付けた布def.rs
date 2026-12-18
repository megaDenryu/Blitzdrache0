//! @explain @purpose @contract 1つの描画対象へ付けた布の資源と、その描画対象の組。描画対象を一緒に持つのは、描画束の解除がその描画束へ付けた布だけを外すためである。
//!
//! 注意: 動く目標を持つ布は、同じ描画対象へ付けたスキンのスキン済み頂点バッファを読む。作るときに同じ描画対象のスキンだけを
//! 渡すため、その布とスキンは必ず同じ描画束に属し、描画束の解除で一緒に外れる。

use crate::vulkan::cloth::布の資源;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::描画束id::描画束の中の対象;

pub(in crate::renderer) struct 付けた布 {
    対象: 描画束の中の対象,
    布: 布の資源,
}

impl 付けた布 {
    pub(in crate::renderer) fn new(対象: 描画束の中の対象, 布: 布の資源) -> Self {
        Self { 対象, 布 }
    }

    pub(in crate::renderer) fn 対象(&self) -> 描画束の中の対象 {
        self.対象
    }

    pub(in crate::renderer) fn 布(&self) -> &布の資源 {
        &self.布
    }

    // @contract 前提: GPUがこの資源を使い終えている(まだ1度も描いていないか、破棄待ちを経た)。
    pub(in crate::renderer) fn 破棄する(self, device: &GPUデバイス) {
        self.布.破棄する(device);
    }
}
