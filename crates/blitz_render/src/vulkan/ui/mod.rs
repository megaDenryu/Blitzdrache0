//! 開発用UI(egui)描画一式: テクスチャ台帳・ディスクリプタ・パイプライン・フレームごとジオメトリバッファ。
//! 常に生成し(F3トグルはblitz_app側の実行有無で表現)、`フレーム描画入力::UI描画`が`None`の間はグラフへパスを積まない(判断33・34)。
//! テクスチャの一部の書き換えは作り直さずに画像の領域だけへ写す(`部分の書き換え`)。

mod descriptor;
mod geometry;
mod pipeline;
mod registry;
mod texture;
#[path = "部分の書き換え.rs"]
pub(crate) mod 部分の書き換え;

use ash::vk;

use crate::error::レンダラーError;
use crate::shader_set::シェーダー一式;
use crate::ui_texture_id::UIテクスチャID;
use crate::ui_texture_material::{UIテクスチャの書き込み位置, UIテクスチャ素材};
use crate::ui_vertex::UI頂点;
use crate::uiテクスチャの補間の定義::UIテクスチャの補間;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::sync::フレームスロット添字;
use crate::vulkan::tracked_device::GPUデバイス;
use crate::vulkan::transfer::ステージング経由の転送係;

/// 提示が止まっている間に溜めてよい、外したテクスチャの破棄待ちの件数。ディスクリプタプールの枠(`descriptor::最大テクスチャ数`)を使い切る前に解放する。
const 見送り中に溜めてよい破棄待ちの上限: usize = 8;

pub(crate) struct UIリソース {
    テクスチャ台帳: registry::UIテクスチャレジストリ,
    pipeline: pipeline::UIパイプライン,
    ジオメトリ: geometry::UIジオメトリバッファ,
}

impl UIリソース {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, カラー形式: vk::Format, シェーダー: &シェーダー一式) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let mut テクスチャ台帳 = registry::UIテクスチャレジストリ::try_new(確保係)?;
        let pipeline = match pipeline::UIパイプライン::try_new(確保係, カラー形式, テクスチャ台帳.layout(), シェーダー) {
            Ok(pipeline) => pipeline,
            Err(誤り) => {
                テクスチャ台帳.破棄する(device);
                return Err(誤り);
            }
        };
        Ok(Self {
            テクスチャ台帳,
            pipeline,
            ジオメトリ: geometry::UIジオメトリバッファ::new(),
        })
    }

    pub(crate) fn try_テクスチャを反映する(&mut self, 転送係: ステージング経由の転送係<'_>, id: UIテクスチャID, 素材: &UIテクスチャ素材, 補間: UIテクスチャの補間) -> Result<(), レンダラーError> {
        self.テクスチャ台帳.try_反映する(転送係, id, 素材, 補間)
    }

    /// 登録したテクスチャの一部を、作り直さずに書き換える。次にUIを描くフレームで写す(容量を超えたときだけその場で写す)。
    pub(crate) fn try_setテクスチャの一部(
        &mut self, 転送係: ステージング経由の転送係<'_>, id: UIテクスチャID, 位置: UIテクスチャの書き込み位置, 素材: UIテクスチャ素材
    ) -> Result<(), レンダラーError> {
        self.テクスチャ台帳.try_set一部(転送係, 部分の書き換え::待っている部分の書き換え::new(id, 位置, 素材))
    }

    pub(crate) fn テクスチャを削除する(&mut self, id: UIテクスチャID) {
        self.テクスチャ台帳.削除する(id);
    }

    /// 待っている部分の書き換えをこのスロットの書き込み元へ写し、UIの描画パスより前に積む転送を返す。前提: このスロットの描画完了フェンスは待機済みである。
    pub(crate) fn try_待っている書き換えをスロットへ写す(
        &mut self, device: &ash::Device, フレーム添字: フレームスロット添字
    ) -> Result<Vec<部分の書き換え::UIテクスチャの部分の転送>, レンダラーError> {
        self.テクスチャ台帳.try_待っている書き換えをスロットへ写す(device, フレーム添字)
    }

    /// 前提: 提示したフレーム1つにつきちょうど1回呼ぶ。作り直しと削除で外したテクスチャのうち、進行中のフレームが使い終えたものを捨てる。
    pub(crate) fn update破棄待ち(&mut self, device: &GPUデバイス) {
        self.テクスチャ台帳.update破棄待ち(device);
    }

    /// 提示が止まって破棄待ちを進められない間に、外したテクスチャが溜めてよい上限まで溜まったか。溜まったら呼び出し元がGPUの全作業の完了を待ってすべて捨てる。
    pub(crate) fn 見送り中に溜めてよい破棄待ちの上限に達したか(&self) -> bool {
        self.テクスチャ台帳.破棄待ちの件数() >= 見送り中に溜めてよい破棄待ちの上限
    }

    /// 前提: 呼び出し元がGPUの全作業の完了を待っている。
    pub(crate) fn 破棄待ちを全て破棄する(&mut self, device: &GPUデバイス) {
        self.テクスチャ台帳.破棄待ちを全て破棄する(device);
    }

    pub(crate) fn ディスクリプタセットを取得する(&self, id: UIテクスチャID) -> vk::DescriptorSet {
        self.テクスチャ台帳.ディスクリプタセットを取得する(id)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn try_ジオメトリを書き込む(
        &mut self, 確保係: &GPU資源の確保係<'_>, フレーム添字: フレームスロット添字, 頂点一覧: &[UI頂点], インデックス一覧: &[u32]
    ) -> Result<(vk::Buffer, vk::Buffer), レンダラーError> {
        self.ジオメトリ.try_書き込む(確保係, フレーム添字, 頂点一覧, インデックス一覧)
    }

    pub(crate) fn pipeline_handle(&self) -> vk::Pipeline {
        self.pipeline.handle
    }

    pub(crate) fn pipeline_layout(&self) -> vk::PipelineLayout {
        self.pipeline.layout
    }

    pub(crate) fn 破棄する(&mut self, device: &GPUデバイス) {
        self.ジオメトリ.破棄する(device);
        self.pipeline.破棄する(device);
        self.テクスチャ台帳.破棄する(device);
    }
}
