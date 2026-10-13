//! 1回の送信と提示へ渡す材料。1フレームは1本のコマンドバッファを1回だけ送信し、そのフレームで絵を出すウインドウのそれぞれへ1回ずつ提示する。
//! 送信は、どのウインドウの画像の取得も待ち、どのウインドウの提示セマフォも知らせる。提示は、全ウインドウのスワップチェーンを1回の提示の呼び出しへ並べる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断22」

use ash::vk;

use crate::vulkan::swapchain::スワップチェーン画像添字;

/// 1つのウインドウへ出す、取得済みの画像1枚ぶんの提示の材料。
pub(crate) struct 提示する画像 {
    pub(crate) swapchain: vk::SwapchainKHR,
    pub(crate) 画像添字: スワップチェーン画像添字,
    pub(crate) 取得セマフォ: vk::Semaphore, // この画像の取得が済んだことを送信へ知らせるセマフォ
    pub(crate) 提示セマフォ: vk::Semaphore, // 送信が知らせ、このスワップチェーンへの提示が待つセマフォ
    pub(crate) 提示id: Option<u64>,         // 実表示時刻を計測しているウインドウだけ`Some`。提示に付ける単調増加のID
}

/// 1回の送信と提示の材料。`画像一覧`は空でなく、提示の結末はこの並びの順に返る。
pub(crate) struct 送信と提示の材料<'a> {
    pub(crate) loader: &'a ash::khr::swapchain::Device,
    pub(crate) 描画完了フェンス: vk::Fence,
    pub(crate) 画像一覧: &'a [提示する画像],
}
