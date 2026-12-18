//! @explain @purpose @contract XPBDの並列方式の計測の資源(Issue #35): バッファ群・ディスクリプタ・方式ごとのコンピュートパイプラインと、
//! ウインドウを持たないGPUでの進行。本番の布の経路(`vulkan::cloth`)とは資源もパスも共有しない。
//! 生成の局面はこのファイル、パスの積み方は`passes`、進行と入口は`run`、GPU時間は`timing`、読み戻しは`readback`が持つ。

#[path = "xpbd計測の資源/buffers.rs"]
mod buffers;
#[path = "xpbd計測の資源/descriptor.rs"]
mod descriptor;
#[path = "xpbd計測の資源/params.rs"]
pub(crate) mod params;
#[path = "xpbd計測の資源/passes.rs"]
mod passes;
#[path = "xpbd計測の資源/pipelines.rs"]
mod pipelines;
#[path = "xpbd計測の資源/readback.rs"]
mod readback;
#[path = "xpbd計測の資源/run.rs"]
mod run;
#[path = "xpbd計測の資源/timing.rs"]
mod timing;
#[path = "xpbd計測の資源/パスの名前.rs"]
pub(crate) mod パスの名前;

use crate::error::レンダラーError;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::xpbdソルバーの計測::XPBDシェーダー;
use crate::xpbdソルバーの計測::XPBD計測の条件;
use crate::xpbdソルバーの計測::{XPBD彩色の区間, XPBD計測素材};

pub(crate) use run::try_走らせて読み戻す;

pub(crate) struct XPBD計測の資源 {
    バッファ: buffers::XPBD計測バッファ,
    ディスクリプタ: descriptor::XPBD計測ディスクリプタ,
    パイプライン群: pipelines::XPBD計測パイプライン群,
    色の区間list: Vec<XPBD彩色の区間>,
    点の数: u32,
    拘束の数: u32,
}

impl XPBD計測の資源 {
    fn try_new(転送係: ステージング経由の転送係<'_>, 素材: &XPBD計測素材, 条件: &XPBD計測の条件, シェーダー: &XPBDシェーダー) -> Result<Self, レンダラーError> {
        let device = 転送係.論理デバイス();
        let バッファ = buffers::XPBD計測バッファ::try_new(転送係, 素材)?;
        let ディスクリプタ = match descriptor::XPBD計測ディスクリプタ::try_new(device, &バッファ) {
            Ok(一式) => 一式,
            Err(エラー) => {
                バッファ.破棄する(device);
                return Err(エラー);
            }
        };
        let パイプライン群 = match pipelines::XPBD計測パイプライン群::try_new(転送係.確保係(), ディスクリプタ.レイアウトのハンドル(), シェーダー, 条件.方式) {
            Ok(群) => 群,
            Err(エラー) => {
                ディスクリプタ.破棄する(device);
                バッファ.破棄する(device);
                return Err(エラー);
            }
        };
        Ok(Self {
            バッファ,
            ディスクリプタ,
            パイプライン群,
            色の区間list: 素材.色の区間list.clone(),
            点の数: 素材.点の数,
            拘束の数: 素材.拘束の数,
        })
    }

    fn 破棄する(&self, device: &GPUデバイス) {
        self.パイプライン群.破棄する(device);
        self.ディスクリプタ.破棄する(device);
        self.バッファ.破棄する(device);
    }
}
