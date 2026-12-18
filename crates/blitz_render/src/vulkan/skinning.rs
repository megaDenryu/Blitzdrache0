//! @explain GPUスキニングの資源(判断44): レスト頂点・スキン属性・スキン行列(進行中フレーム2重)・
//! スキン済み頂点バッファと、コンピュートパイプライン+ディスクリプタ。
//! スキン付きシーンのときのみレンダラーが保持する。バッファは`buffers`、
//! ディスクリプタは`descriptor`、パイプラインは`pipeline`にある。

#[path = "skinning/buffers.rs"]
mod buffers;
#[path = "skinning/create.rs"]
mod create;
#[path = "skinning/descriptor.rs"]
mod descriptor;
#[path = "skinning/inputs.rs"]
mod inputs;
#[path = "skinning/pipeline.rs"]
mod pipeline;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::描画完了を待ち終えたスロット;

pub(crate) struct スキニングの資源 {
    バッファ: buffers::スキニングバッファ,
    ディスクリプタ: descriptor::スキニングディスクリプタ,
    パイプライン: pipeline::スキニングパイプライン,
    pub(crate) 頂点数: u32,
    ジョイント数: usize,
}

impl スキニングの資源 {
    /// @explain スキン済み頂点バッファ(シーン/シャドウパスが頂点入力として読む)。
    pub(crate) fn 出力バッファ(&self) -> vk::Buffer {
        self.バッファ.出力.バッファのハンドル()
    }

    /// @explain このフレームのスキン行列(列優先4x4)を書き込む。
    pub(crate) fn try_行列を書き込む(&self, device: &GPUデバイス, 描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット, 行列一覧: &[[f32; 16]]) -> Result<(), レンダラーError> {
        if 行列一覧.len() != self.ジョイント数 {
            panic!("スキン行列数{}がジョイント数{}と一致しない(呼び出し側の配線のバグ)", 行列一覧.len(), self.ジョイント数);
        }
        self.バッファ.try_行列を書き込む(device, 描画完了を待ち終えたスロット, 行列一覧)
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.パイプライン.破棄する(device);
        self.ディスクリプタ.破棄する(device);
        self.バッファ.破棄する(device);
    }
}
