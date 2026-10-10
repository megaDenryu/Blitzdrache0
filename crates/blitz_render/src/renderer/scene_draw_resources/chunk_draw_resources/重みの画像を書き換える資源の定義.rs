//! 重みの画像を書き換えると宣言した描画対象1つぶんの、最後に受け取った重みのCPU側の控えと写した版の記録(`重みの控えと写した版`)と、進行中フレーム数ぶんのホスト可視の書き込み元。
//! 触れるのは自分が確保したバッファと、控えと写した版の記録だけである。画像そのものは材質資源表の世代が所有する。
//!
//! 書き込み元をスロットごとに持つのは、頂点を書き換える描画対象と同じ理由である。1本を毎フレーム書き換えると、前のフレームの転送を
//! GPUが読んでいる最中に上書きすることになる。確保は束の追加の1度だけであり、毎フレームの受け取りと写しは確保も解放も完了待ちも起こさない。
//!
//! 画像へ写す要否(版と資源表世代の組)は `重みの控えと写した版` が決める。

#[path = "重みの画像を書き換える資源の定義/重みの控えと写した版の定義.rs"]
mod 重みの控えと写した版の定義;

use ash::vk;

use crate::draw_bundle_id::描画対象の添字;
use crate::error::{レンダラーError, 重みの画像の書き換えError};
use crate::render_object_material::描画対象素材;
use crate::render_scene_material::重みの画像を書き換える描画対象の宣言;
use crate::texture_material::テクスチャ素材;
use crate::vulkan::allocator::{GPU資源の確保係, フレームスロットごとのバッファ};
use crate::vulkan::material_table::資源表世代ID;
use crate::vulkan::sync::フレームスロット添字;
use crate::vulkan::tracked_device::GPUデバイス;
use 重みの控えと写した版の定義::重みの控えと写した版;

pub(in crate::renderer::scene_draw_resources) struct 重みの画像を書き換える資源 {
    描画対象の添字: 描画対象の添字,
    寸法: vk::Extent2D, // 重みの画像の幅と高さ。読込時から変えない
    控えと写した版: 重みの控えと写した版,
    スロットごとの書き込み元: フレームスロットごとのバッファ, // 転送の元。そのスロットのフェンスを待った後にだけ書く
}

impl 重みの画像を書き換える資源 {
    /// 宣言ごとに1つずつ作る。途中で失敗したときは、そこまでに作ったぶんをすべて解放してからエラーを返す。
    /// 前提: 宣言は描画シーン素材が受け付けたものであり、宣言した描画対象は地表の層の重みの画像を1枚以上持つ。
    pub(in crate::renderer::scene_draw_resources) fn try_宣言ごとに生成する(
        確保係: &GPU資源の確保係<'_>, 宣言一覧: &[重みの画像を書き換える描画対象の宣言], 描画対象一覧: &[描画対象素材]
    ) -> Result<Vec<Self>, レンダラーError> {
        let mut 一覧 = Vec::with_capacity(宣言一覧.len());
        for 宣言 in 宣言一覧 {
            let 添字 = 宣言.描画対象の添字().並び順を返す();
            let Some(先頭の重み) = 描画対象一覧.get(添字).and_then(|描画対象| 描画対象.地表の層の重みの一覧().next()) else {
                panic!("重みの画像を書き換える{添字}番目の描画対象が地表の層の重みを持たない(宣言の受け付けが確かめた不変条件が破れている)");
            };
            match Self::try_new(確保係, 宣言.描画対象の添字(), 先頭の重み) {
                Ok(資源) => 一覧.push(資源),
                Err(誤り) => {
                    for 資源 in &一覧 {
                        資源.破棄する(確保係.論理デバイス());
                    }
                    return Err(誤り);
                }
            }
        }
        Ok(一覧)
    }

    fn try_new(確保係: &GPU資源の確保係<'_>, 描画対象の添字: 描画対象の添字, 重み: &テクスチャ素材) -> Result<Self, レンダラーError> {
        let Some(原寸の段) = 重み.段ごとのバイト列().first() else {
            panic!("重みの画像が段を1つも持たない(テクスチャ素材の生成の検査が確かめた不変条件が破れている)");
        };
        let スロットごとの書き込み元 = 確保係.try_フレームスロットごとのホスト可視バッファを確保して書き込む(原寸の段, vk::BufferUsageFlags::TRANSFER_SRC)?;
        Ok(Self {
            描画対象の添字,
            寸法: vk::Extent2D { width: 重み.幅(), height: 重み.高さ() },
            控えと写した版: 重みの控えと写した版::from読込時の重み(原寸の段.clone()),
            スロットごとの書き込み元,
        })
    }

    pub(in crate::renderer::scene_draw_resources) fn 描画対象の添字(&self) -> 描画対象の添字 {
        self.描画対象の添字
    }

    pub(in crate::renderer::scene_draw_resources) fn 寸法(&self) -> vk::Extent2D {
        self.寸法
    }

    /// 次に描くフレームから使う重みを控えへ写し、版を1つ進める。長さが画像と違えば控えを1バイトも変えずに拒む。
    pub(in crate::renderer::scene_draw_resources) fn try_set重み(&mut self, rgba8: &[u8]) -> Result<(), 重みの画像の書き換えError> {
        self.控えと写した版.try_set重み(rgba8)
    }

    /// このフレームが束縛する世代の画像が最新の版を持っていなければ、控えをこのスロットの書き込み元へ写し、転送の元のバッファを返す。
    /// 持っていれば何も書かずに`None`を返す。返したときは、呼び出し元がそのフレームの中で転送を積む。
    /// 前提: このスロットの描画完了フェンスは待機済みであり、GPUはこのスロットの書き込み元を読んでいない。
    pub(in crate::renderer::scene_draw_resources) fn try_要ならスロットへ写す(&mut self, device: &ash::Device, スロット: フレームスロット添字, 世代id: 資源表世代ID) -> Result<Option<vk::Buffer>, レンダラーError> {
        let Some(控え) = self.控えと写した版.世代の画像へ写す控え(世代id) else {
            return Ok(None);
        };
        self.スロットごとの書き込み元.try_スロットの中身を書き換える(device, スロット, 控え)?;
        self.控えと写した版.世代の画像へ写したことを書き留める(世代id);
        Ok(Some(self.スロットごとの書き込み元.スロットのバッファ(スロット)))
    }

    /// 前提: 呼び出し元がGPU側の使用完了を保証する。
    pub(in crate::renderer::scene_draw_resources) fn 破棄する(&self, device: &GPUデバイス) {
        self.スロットごとの書き込み元.破棄する(device);
    }
}
