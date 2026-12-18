//! @contract @purpose @external @coupled @see @explain 立方体配列を生成直後に一度だけ深度読み取りのレイアウトへ移す局面。呼ばれるのはレンダラー生成時の1回だけである。
//!
//! グラフの中では、シーン描画がこの画像を深度読み取りとして宣言するため、完全な描き方の視点を描くフレームは影のパスの有無によらずレンダーグラフが配置を移す
//! (参照: `crates/blitz_render/src/vulkan/frame/record/フレームのグラフの組み立て/基本画像.rs`の`シーン描画が標本する影の読み`)。
//! この移動は、グラフが一度もこの画像を登録していない時点でも、画素段のディスクリプタが宣言する配置と画像の配置を一致させておくためにある。
//! 束縛された画像が宣言どおりのレイアウトに無い状態は検証層が指摘する(実際に検証層で観測した)。
//!
//! 中身は移さない。層の内容は未定義のままであり、影を落とす灯が現れた面だけが最初の命令を積む工程で内容を持つ。
//! 内容が未定義の層を標本する経路は、局所光レコードの影の有無の選択肢が閉じている。

use ash::vk;

use super::{点光源の影の層数, 点光源の影の立方体配列};
use crate::error::レンダラーError;
use crate::vulkan::gpu命令の積み先::積み込みを開始したコマンドバッファ;
use crate::vulkan::transfer::転送実行環境;

impl 点光源の影の立方体配列 {
    pub(crate) fn try_初期レイアウトを深度読み取りへ整える(&self, 転送環境: &転送実行環境) -> Result<(), レンダラーError> {
        let セッション = 転送環境.try_転送コマンドを積み始める()?;
        let 部分範囲 = vk::ImageSubresourceRange::default()
            .aspect_mask(vk::ImageAspectFlags::DEPTH)
            .base_mip_level(0)
            .level_count(1)
            .base_array_layer(0)
            .layer_count(点光源の影の層数());
        let バリア = vk::ImageMemoryBarrier2::default()
            .src_stage_mask(vk::PipelineStageFlags2::NONE)
            .src_access_mask(vk::AccessFlags2::NONE)
            .dst_stage_mask(vk::PipelineStageFlags2::FRAGMENT_SHADER)
            .dst_access_mask(vk::AccessFlags2::SHADER_SAMPLED_READ)
            .old_layout(vk::ImageLayout::UNDEFINED)
            .new_layout(vk::ImageLayout::DEPTH_READ_ONLY_OPTIMAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(self.画像)
            .subresource_range(部分範囲);
        let 障壁一覧 = [バリア];
        let 依存情報 = vk::DependencyInfo::default().image_memory_barriers(&障壁一覧);
        // @safety 安全性: コマンドバッファは積み込み中であり、画像はbind_image_memory済みで他の誰も使っていない。
        let 積み先 = セッション.積み先();
        unsafe {
            積み先.論理デバイス().cmd_pipeline_barrier2(積み先.コマンドバッファ(), &依存情報);
        }
        セッション.try_送信して完了を待つ()
    }
}
