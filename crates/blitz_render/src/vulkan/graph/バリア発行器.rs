//! @explain @see @contract バリア導出結果(画像バリア記述・バッファバリア記述)を実際のVulkan呼び出しへ変換する。
//! バリア発行の呼び出しは、グラフ実行器のこの1箇所に集約する
//! （参照: `_doc/設計/レンダーグラフ.md`「M5のDoD対応」）。

use ash::vk;

use super::registry::画像レジストリ;
use super::バッファの登録簿::バッファレジストリ;
use super::バッファバリアの導出::バッファバリア記述;
use super::バリアの導出::画像バリア記述;
use crate::vulkan::gpu命令の積み先::GPU命令の積み先;

pub(super) struct バリア発行器<'a> {
    積み先: GPU命令の積み先<'a>,
    画像レジストリ: &'a 画像レジストリ,
    バッファレジストリ: &'a バッファレジストリ,
    vk画像バリア一覧: Vec<vk::ImageMemoryBarrier2<'static>>,
    vkバッファバリア一覧: Vec<vk::BufferMemoryBarrier2<'static>>,
}

impl<'a> バリア発行器<'a> {
    pub(super) fn new(積み先: GPU命令の積み先<'a>, 画像レジストリ: &'a 画像レジストリ, バッファレジストリ: &'a バッファレジストリ) -> Self {
        Self {
            積み先,
            画像レジストリ,
            バッファレジストリ,
            vk画像バリア一覧: Vec::new(),
            vkバッファバリア一覧: Vec::new(),
        }
    }

    // @explain 画像・バッファのバリアを1回の命令で発行する。一覧の容量は同じグラフのパス間で再利用する。
    pub(super) fn バリアを発行する(&mut self, 画像バリア一覧: &[画像バリア記述], バッファバリア一覧: &[バッファバリア記述]) {
        self.vk画像バリア一覧.clear();
        self.vkバッファバリア一覧.clear();
        if 画像バリア一覧.is_empty() && バッファバリア一覧.is_empty() {
            return;
        }
        self.vk画像バリア一覧.extend(画像バリア一覧.iter().map(|バリア| バリア.to画像メモリバリア(self.画像レジストリ)));
        self.vkバッファバリア一覧.extend(バッファバリア一覧.iter().map(|バリア| バリア.toバッファメモリバリア(self.バッファレジストリ)));
        let 依存情報 = vk::DependencyInfo::default().image_memory_barriers(&self.vk画像バリア一覧).buffer_memory_barriers(&self.vkバッファバリア一覧);
        // @safety 安全性: command_bufferは命令を積んでいる途中で、各画像・バッファはレジストリに登録済みのVulkanリソース。一覧は命令の発行が返るまで有効である。
        unsafe { self.積み先.論理デバイス().cmd_pipeline_barrier2(self.積み先.コマンドバッファ(), &依存情報) };
    }
}

impl 画像バリア記述 {
    // @contract 生成する記述はハンドルと数値だけを持ち、p_nextも空であるため、入力を借用しない。
    fn to画像メモリバリア(&self, レジストリ: &画像レジストリ) -> vk::ImageMemoryBarrier2<'static> {
        let 部分範囲 = レジストリ.アスペクト(self.ハンドル).部分範囲();
        vk::ImageMemoryBarrier2::default()
            .src_stage_mask(self.前.stage)
            .src_access_mask(self.前.access)
            .dst_stage_mask(self.今.stage)
            .dst_access_mask(self.今.access)
            .old_layout(self.前.layout)
            .new_layout(self.今.layout)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(レジストリ.画像(self.ハンドル))
            .subresource_range(部分範囲)
    }
}

impl バッファバリア記述 {
    fn toバッファメモリバリア(&self, レジストリ: &バッファレジストリ) -> vk::BufferMemoryBarrier2<'static> {
        vk::BufferMemoryBarrier2::default()
            .src_stage_mask(self.前.stage)
            .src_access_mask(self.前.access)
            .dst_stage_mask(self.今.stage)
            .dst_access_mask(self.今.access)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .buffer(レジストリ.バッファ(self.ハンドル))
            .offset(0)
            .size(vk::WHOLE_SIZE)
    }
}
