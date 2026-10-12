//! 破棄局面: 終了時に1度と、提示の寸法の変更のたびに1度呼ぶ2資源の破棄。
//! 2つはどちらも論理デバイス水準のオブジェクトで、提示セマフォとスワップチェーン画像ビューのあいだに
//! Vulkanの破棄順序の制約は無いため、この2行の順序に意味は無い。意味があるのは2つが1回の呼び出しで揃って落ちること、
//! すなわち片方だけが残った束を作れないことである。
//!
//! 前提: GPU上の全作業の完了待ちは呼び出し元が済ませる。
//! 参照: crates/blitz_render/src/renderer/destroy.rs がレンダラー全体の破棄順を持つ。

use super::提示資源;
use crate::vulkan::gpuの装置::GPUの装置;

impl 提示資源 {
    pub(in crate::renderer) fn 破棄する(&self, 装置: &GPUの装置) {
        let device = 装置.device();
        self.提示同期.破棄する(device);
        self.swapchain.破棄する(device, 装置.swapchain_loader());
    }
}
