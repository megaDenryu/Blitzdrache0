//! @explain スキニングのバッファ、ディスクリプタ、パイプラインを順に生成する。

use super::{buffers, descriptor, pipeline, スキニングの資源};
use crate::error::レンダラーError;
use crate::vertex::頂点;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::コンピュートシェーダーdef::コンピュートシェーダー;
use crate::スキンメッシュ素材def::スキンメッシュ素材;

impl スキニングの資源 {
    pub(crate) fn try_new(転送係: ステージング経由の転送係<'_>, 頂点一覧: &[頂点], 素材: &スキンメッシュ素材, シェーダー: &コンピュートシェーダー) -> Result<Self, レンダラーError> {
        let device = 転送係.論理デバイス();
        let 確保係 = 転送係.確保係();
        if 素材.属性一覧().len() != 頂点一覧.len() {
            return Err(crate::error::生成要求不一致Error::スキン属性数不一致 {
                属性数: 素材.属性一覧().len(),
                頂点数: 頂点一覧.len(),
            }
            .into());
        }
        let 頂点数 = u32::try_from(頂点一覧.len()).unwrap_or_else(|_| panic!("頂点数がu32に収まらない: {}", 頂点一覧.len()));

        let バッファ = buffers::スキニングバッファ::try_new(転送係, 頂点一覧, 素材)?;
        let ディスクリプタ = match descriptor::スキニングディスクリプタ::try_new(device, &バッファ) {
            Ok(ディスクリプタ) => ディスクリプタ,
            Err(エラー) => {
                バッファ.破棄する(device);
                return Err(エラー);
            }
        };
        let パイプライン = match pipeline::スキニングパイプライン::try_new(確保係, ディスクリプタ.レイアウトのハンドル(), シェーダー.コード()) {
            Ok(パイプライン) => パイプライン,
            Err(エラー) => {
                ディスクリプタ.破棄する(device);
                バッファ.破棄する(device);
                return Err(エラー);
            }
        };
        Ok(Self {
            バッファ,
            ディスクリプタ,
            パイプライン,
            頂点数,
            ジョイント数: 素材.ジョイント数(),
        })
    }
}
