//! 束1つぶんのGPU資源を確保する局面。呼ばれるのは束の読込時の1度だけであり、毎フレームの走査とは呼び出し頻度が異なる。
//! 途中で失敗したときに確保済みの資源を逆順で解放する規律をここが持つため、毎フレームの読み取り側にはその分岐が現れない。

use super::super::create::チャンク描画資源生成材料;
use super::super::render_object_resources::{self, 描画対象資源};
use super::{チャンク描画資源, 資源一覧を破棄する, 重みの画像を書き換える資源};
use crate::draw_bundle_id::描画束ID;
use crate::error::レンダラーError;
use crate::render_object_material::描画対象素材;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::{シーンセットレイアウト, ジオメトリセット参照, 描画対象ディスクリプタプール};
use crate::vulkan::tracked_device::GPUデバイス;
use crate::vulkan::visible_id::可視ID列バッファ;

impl チャンク描画資源 {
    /// 失敗したときは生成途中のGPU資源をすべて解放してからエラーを返すため、呼び出し元は自分が保持中の束をそのまま使い続けられる。
    pub(in crate::renderer::scene_draw_resources) fn try_new(
        確保係: &GPU資源の確保係<'_>, 材料: チャンク描画資源生成材料<'_>, id: 描画束ID, 描画対象一覧: &[描画対象素材]
    ) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 影の出し方 = 材料.影の出し方;
        let 描画対象資源一覧 = render_object_resources::try_描画対象資源一覧を生成する(材料.転送係, 描画対象一覧, 材料.材質id一覧, 材料.動く個体一覧, 材料.頂点を書き換える描画対象一覧)?;
        let 単一個体用可視id列 = match 可視ID列バッファ::try_new(材料.転送係.確保係(), 1) {
            Ok(値) => 値,
            Err(誤り) => {
                資源一覧を破棄する(device, &描画対象資源一覧);
                return Err(誤り);
            }
        };
        let ディスクリプタ = match try_ディスクリプタを生成する(device, 材料.セットレイアウト, &描画対象資源一覧, &単一個体用可視id列) {
            Ok(値) => 値,
            Err(誤り) => {
                単一個体用可視id列.破棄する(device);
                資源一覧を破棄する(device, &描画対象資源一覧);
                return Err(誤り);
            }
        };
        let 重みの画像を書き換える資源一覧 = match 重みの画像を書き換える資源::try_宣言ごとに生成する(確保係, 材料.重みの画像を書き換える描画対象一覧, 描画対象一覧) {
            Ok(値) => 値,
            Err(誤り) => {
                ディスクリプタ.破棄する(device);
                単一個体用可視id列.破棄する(device);
                資源一覧を破棄する(device, &描画対象資源一覧);
                return Err(誤り);
            }
        };
        Ok(Self {
            id,
            影の出し方,
            描画対象資源一覧,
            単一個体用可視id列,
            ディスクリプタ,
            重みの画像を書き換える資源一覧,
        })
    }
}

fn try_ディスクリプタを生成する(
    device: &GPUデバイス,
    セットレイアウト: &シーンセットレイアウト,
    描画対象資源一覧: &[描画対象資源],
    単一個体用可視id列: &可視ID列バッファ,
) -> Result<描画対象ディスクリプタプール, レンダラーError> {
    let ジオメトリ参照一覧 = 描画対象資源一覧.iter().map(|資源| 資源.toジオメトリセット参照(単一個体用可視id列)).collect::<Vec<ジオメトリセット参照>>();
    描画対象ディスクリプタプール::try_new(device, セットレイアウト, &ジオメトリ参照一覧)
}
