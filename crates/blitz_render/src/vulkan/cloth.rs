//! @explain 布シミュレーションの資源(判断52〜54): バッファ群・統一ディスクリプタ・コンピュート12本・
//! 布描画パイプライン。`--cloth`指定のスキン付きシーンのときのみレンダラーが保持する。
//! 生成手順は`create`、描画入力の組み立ては`inputs`にある。

#[path = "cloth/buffers.rs"]
mod buffers;
#[path = "cloth/create.rs"]
mod create;
#[path = "cloth/descriptor.rs"]
mod descriptor;
#[path = "cloth/inputs.rs"]
mod inputs;
#[path = "cloth/params.rs"]
mod params;
#[path = "cloth/pipelines.rs"]
mod pipelines;
#[path = "cloth/readback.rs"]
mod readback;
#[path = "cloth/write.rs"]
mod write;
#[path = "cloth/読み戻しの受け皿.rs"]
mod 読み戻しの受け皿;

use crate::error::レンダラーError;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::pipeline::パイプライン;
use crate::vulkan::sync::描画完了を待ち終えたスロット;
use crate::フレーム描画入力def::布フレーム入力;

pub(crate) struct 布の資源 {
    バッファ: buffers::布バッファ,
    ディスクリプタ: descriptor::布ディスクリプタ,
    パイプライン群: pipelines::布パイプライン群,
    pub(crate) 描画パイプライン: パイプライン,
    固定部: params::固定部,
    pub(crate) インデックス数: u32,
}

impl 布の資源 {
    /// @explain 介入バイト列の長さも検証する。
    pub(crate) fn try_フレーム入力を書き込む(&self, device: &GPUデバイス, 描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット, 入力: &布フレーム入力) -> Result<(), レンダラーError> {
        if 入力.介入件数 > params::介入上限件数 || 入力.介入バイト列.len() != usize::try_from(入力.介入件数 * 32).unwrap_or_else(|_| panic!("介入バイト長がusizeに収まらない")) {
            return Err(crate::error::布Error::介入不正 {
                件数: 入力.介入件数,
                バイト長: 入力.介入バイト列.len(),
            }
            .into());
        }
        if !入力.介入バイト列.is_empty() {
            self.バッファ.try_介入を書き込む(device, 描画完了を待ち終えたスロット, &入力.介入バイト列)?;
        }
        self.バッファ.try_定数を書き込む(device, 描画完了を待ち終えたスロット, &params::toバイト列(&self.固定部, 入力))
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.描画パイプライン.破棄する(device);
        self.パイプライン群.破棄する(device);
        self.ディスクリプタ.破棄する(device);
        self.バッファ.破棄する(device);
    }
}
