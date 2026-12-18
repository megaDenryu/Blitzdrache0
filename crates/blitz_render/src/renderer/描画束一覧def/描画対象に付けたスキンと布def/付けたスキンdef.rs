//! @explain @purpose 1つの描画対象へ付けたスキニングの資源と、その描画対象の組。描画対象を一緒に持つのは、作業領域の充填がその1つの描画対象の
//! 頂点だけを差し替え、描画束の解除がその描画束へ付けたスキンだけを外すためである。

use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::skinning::スキニングの資源;
use crate::描画束id::描画束の中の対象;

pub(in crate::renderer) struct 付けたスキン {
    対象: 描画束の中の対象,
    スキニング資源: スキニングの資源,
}

impl 付けたスキン {
    pub(in crate::renderer) fn new(対象: 描画束の中の対象, スキニング資源: スキニングの資源) -> Self {
        Self { 対象, スキニング資源 }
    }

    pub(in crate::renderer) fn 対象(&self) -> 描画束の中の対象 {
        self.対象
    }

    pub(in crate::renderer) fn スキニング(&self) -> &スキニングの資源 {
        &self.スキニング資源
    }

    // @contract 前提: GPUがこの資源を使い終えている(まだ1度も描いていないか、破棄待ちを経た)。
    pub(in crate::renderer) fn 破棄する(self, device: &GPUデバイス) {
        self.スキニング資源.破棄する(device);
    }
}
