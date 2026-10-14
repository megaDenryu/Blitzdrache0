//! GPUタイムスタンプの書き込み(判断30)。パスの前後に書くグラフの実行器と、フレームのグラフの積み始めと積み終わりに書くフレームの記録が、同じ書き方で書く。

use ash::vk;

use crate::vulkan::gpu命令の積み先::GPU命令の積み先;

pub(crate) fn タイムスタンプを書く(積み先: GPU命令の積み先<'_>, pool: vk::QueryPool, クエリ添字: u32) {
    // 安全性: command_bufferは記録中で、poolのこの添字はフレーム記録の積み始めでリセット済み
    // (`frame::session::積み始める`)。ALL_COMMANDS基準はTOP_OF_PIPE相当を
    // 避けるため(参照: `_doc/設計/レンダーグラフ.md`「GPU計測」)。
    unsafe { 積み先.論理デバイス().cmd_write_timestamp2(積み先.コマンドバッファ(), vk::PipelineStageFlags2::ALL_COMMANDS, pool, クエリ添字) };
}
