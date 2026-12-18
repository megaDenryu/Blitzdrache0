//! @explain 布の資源の生成手順。途中で失敗したときは、生成済みの資源を逆順で片付ける。

use std::sync::Arc;

use ash::vk;

use super::{buffers, descriptor, params, pipelines, 布の資源};
use crate::error::レンダラーError;
use crate::vulkan::frame::布の工程の規模;
use crate::vulkan::pipeline::{パイプライン, 描画の標本数, 色パスの描画先, 色パスの添付};
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::布シェーダーdef::布シェーダー;
use crate::布素材def::布素材;

impl 布の資源 {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn try_new(
        転送係: ステージング経由の転送係<'_>,
        シーンカラー形式: vk::Format,
        セットレイアウト: &crate::vulkan::descriptor::シーンセットレイアウト,
        素材: &布素材,
        シェーダー: &布シェーダー,
        スキン済み頂点バッファ: Option<vk::Buffer>,
    ) -> Result<Self, レンダラーError> {
        let device = 転送係.論理デバイス();
        let 確保係 = 転送係.確保係();
        let バッファ = buffers::布バッファ::try_new(転送係, 素材)?;
        let ディスクリプタ = match descriptor::布ディスクリプタ::try_new(device, &バッファ, スキン済み頂点バッファ) {
            Ok(ディスクリプタ) => ディスクリプタ,
            Err(エラー) => {
                バッファ.破棄する(device);
                return Err(エラー);
            }
        };
        let パイプライン群 = match pipelines::try_布パイプライン群を生成する(確保係, ディスクリプタ.レイアウトのハンドル(), シェーダー) {
            Ok(群) => 群,
            Err(エラー) => {
                ディスクリプタ.破棄する(device);
                バッファ.破棄する(device);
                return Err(エラー);
            }
        };
        // @coupled @explain 布描画はシーンと同構成のパイプライン(cull無効・同じ48バイト頂点レイアウト・同じディスクリプタ)。
        let 描画パイプライン = match パイプライン::try_布用に生成する(
            確保係,
            色パスの描画先::new(色パスの添付::色と動きベクトル, シーンカラー形式, crate::vulkan::depth::深度形式, 描画の標本数),
            &セットレイアウト.布描画のセットレイアウト配列(),
            シェーダー.描画.束縛レイアウトで選ぶ(セットレイアウト.照明束縛()),
        ) {
            Ok(パイプライン) => パイプライン,
            Err(エラー) => {
                パイプライン群.破棄する(device);
                ディスクリプタ.破棄する(device);
                バッファ.破棄する(device);
                return Err(エラー);
            }
        };
        let 固定部 = params::固定部 {
            定数: 素材.定数,
            一辺粒子数: 素材.粒子.一辺粒子数(),
            規模: Arc::new(布の工程の規模::from布素材(素材)),
        };
        let インデックス数 = u32::try_from(素材.インデックスlist.len()).unwrap_or_else(|_| panic!("インデックス数がu32に収まらない"));
        Ok(Self {
            バッファ,
            ディスクリプタ,
            パイプライン群,
            描画パイプライン,
            固定部,
            インデックス数,
        })
    }
}
