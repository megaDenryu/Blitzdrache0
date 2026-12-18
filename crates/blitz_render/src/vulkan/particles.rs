//! @explain @contract GPU粒子トイ(判断29)の資源: 粒子ストレージバッファ・専用ディスクリプタ・
//! コンピュート更新パイプライン・粒子描画パイプラインをまとめて生成・破棄する。
//! `--particles`指定時のみレンダラーがこれを保持する(既定は無効)。
//! ビュー定数を結ぶセットは視点ごとに`粒子の視点ごとのセット`として持ち、この資源はレイアウトとパイプラインとバッファだけを全視点で共有する。

#[path = "particles/buffer.rs"]
mod buffer;
#[path = "particles/descriptor.rs"]
mod descriptor;
#[path = "particles/inputs.rs"]
mod inputs;
#[path = "particles/粒子コンピュートパイプラインdef.rs"]
mod 粒子コンピュートパイプラインdef;
#[path = "particles/粒子描画パイプラインdef.rs"]
mod 粒子描画パイプラインdef;

use buffer::粒子バッファ;
use descriptor::粒子ディスクリプタ;

pub(crate) use descriptor::粒子の視点ごとのセット;
use 粒子コンピュートパイプラインdef::粒子コンピュートパイプライン;
use 粒子描画パイプラインdef::粒子描画パイプライン;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::vulkan::uniform::フレームシェーダー定数;
use crate::粒子シェーダーdef::粒子シェーダー;
use crate::粒子素材def::粒子素材;

pub(crate) struct 粒子リソース {
    バッファ: 粒子バッファ,
    ディスクリプタ: 粒子ディスクリプタ,
    コンピュートパイプライン: 粒子コンピュートパイプライン,
    描画パイプライン: 粒子描画パイプライン,
    更新スレッド数: u32,
    描画要素数: u32,
}

impl 粒子リソース {
    pub(crate) fn try_new(転送係: ステージング経由の転送係<'_>, カラー形式: vk::Format, 深度形式: vk::Format, シェーダー: &粒子シェーダー, 素材: &粒子素材) -> Result<Self, レンダラーError> {
        let device = 転送係.論理デバイス();
        let 確保係 = 転送係.確保係();
        let バッファ = 粒子バッファ::try_new(転送係, 素材)?;
        let ディスクリプタ = match 粒子ディスクリプタ::try_new(device) {
            Ok(ディスクリプタ) => ディスクリプタ,
            Err(エラー) => {
                バッファ.破棄する(device);
                return Err(エラー);
            }
        };
        let コンピュートパイプライン = match 粒子コンピュートパイプライン::try_new(確保係, ディスクリプタ.レイアウトのハンドル(), シェーダー.コンピュートコード()) {
            Ok(パイプライン) => パイプライン,
            Err(エラー) => {
                ディスクリプタ.破棄する(device);
                バッファ.破棄する(device);
                return Err(エラー);
            }
        };
        let 描画パイプライン = match 粒子描画パイプライン::try_new(確保係, カラー形式, 深度形式, ディスクリプタ.レイアウトのハンドル(), シェーダー.頂点コード(), シェーダー.画素段コード()) {
            Ok(パイプライン) => パイプライン,
            Err(エラー) => {
                コンピュートパイプライン.破棄する(device);
                ディスクリプタ.破棄する(device);
                バッファ.破棄する(device);
                return Err(エラー);
            }
        };

        Ok(Self {
            バッファ,
            ディスクリプタ,
            コンピュートパイプライン,
            描画パイプライン,
            更新スレッド数: 素材.更新スレッド数,
            描画要素数: 素材.描画要素数,
        })
    }

    /// @explain @contract 1つの視点のセットを、その視点のビュー定数を結んで作る。呼び出しタイミング: 視点ごとの描画資源を作るとき。
    pub(crate) fn try_視点ごとのセットを作る(&self, device: &ash::Device, シェーダー定数: &フレームシェーダー定数) -> Result<粒子の視点ごとのセット, レンダラーError> {
        self.ディスクリプタ.try_視点ごとのセットを作る(device, self.バッファ.バッファのハンドル(), シェーダー定数)
    }

    /// @contract 注意: 全視点の`粒子の視点ごとのセット`を先に破棄する。
    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.描画パイプライン.破棄する(device);
        self.コンピュートパイプライン.破棄する(device);
        self.ディスクリプタ.破棄する(device);
        self.バッファ.破棄する(device);
    }
}
