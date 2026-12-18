//! @explain 空パイプライン: 全画面三角形で深度がクリア値のままの画素だけへ空を描く、深度書き込みのないグラフィックスパイプライン。
//! set0はscene系と同じビューとパスのセット(空パス定数を含む)であり、set1では大気のベイク済み画像を参照する
//! ディスクリプタセットレイアウトを常に足す。

#[path = "空パイプラインdef/assemble.rs"]
mod assemble;
#[path = "空パイプラインdef/create.rs"]
mod create;
#[path = "空パイプラインdef/finish.rs"]
mod finish;

use ash::vk;

pub(crate) struct 空パイプライン {
    pub(crate) handle: vk::Pipeline,
    pub(crate) layout: vk::PipelineLayout,
}

impl 空パイプライン {
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: handle・layoutはSelfが唯一の所有者であり、破棄時点でGPU側の使用が
        // device_wait_idle済みであることを呼び出し元が保証する。
        unsafe {
            device.destroy_pipeline(self.handle, None);
            device.destroy_pipeline_layout(self.layout, None);
        }
    }
}
