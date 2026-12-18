//! @explain @purpose 空中遠近合成パイプライン: 全画面三角形でシーン色へ霞を混ぜる、深度アタッチメントを持たないグラフィックスパイプライン。
//! set0はscene系と同じビューとパスのセットから空パス定数とビュー定数を読み、set1で深度とボリュームを参照する。
//! 画素段の即時定数でそのフレームの最遠距離を受ける。
//!
//! 深度をアタッチメントとして束縛しないのは、同じパスで深度を読みながら深度アタッチメントにも指定すると
//! フィードバックループになるためである。画素の限定は深度比較でなく画素段の`discard`が担う。

#[path = "空中遠近合成パイプラインdef/assemble.rs"]
mod assemble;
#[path = "空中遠近合成パイプラインdef/create.rs"]
mod create;

use ash::vk;

/// @coupled @contract 即時定数のバイト数。`shaders/aerial_composite.slang`の`AerialCompositeCondition`(実数1つ)と一致させる。
const 即時定数バイト数: u32 = 4;

pub(crate) struct 空中遠近合成パイプライン {
    pub(crate) handle: vk::Pipeline,
    pub(crate) layout: vk::PipelineLayout,
}

impl 空中遠近合成パイプライン {
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: handle・layoutはSelfが唯一の所有者であり、破棄時点でGPU側の使用が
        // device_wait_idle済みであることを呼び出し元が保証する。
        unsafe {
            device.destroy_pipeline(self.handle, None);
            device.destroy_pipeline_layout(self.layout, None);
        }
    }
}
