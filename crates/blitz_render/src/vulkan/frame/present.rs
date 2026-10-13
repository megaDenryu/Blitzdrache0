//! 送信が成った後の提示の工程。受け取るのは送信と提示の材料と読み戻しの待機が要るかどうか、返すのはそのフレームの`送信後の結末`である。
//!
//! 送信の局面と分けるのは、ここから先の失敗がGPUへコマンドを渡した後に起きるためであり、呼び出し元の後始末が変わる。
//! 全ウインドウのスワップチェーンを1回の提示の呼び出しへ並べ、スワップチェーンごとの結果を読む。スワップチェーンの陳腐化(`ERROR_OUT_OF_DATE_KHR`)を、そのスワップチェーンの提示劣化へ畳むのもこの工程が持つ。
//! 1つのウインドウが陳腐化しても、ほかのウインドウの提示は成る。

use ash::vk;

use super::types::読み戻しの待機;
use super::送信と提示の材料def::送信と提示の材料;
use super::送信後の結末def::送信後の結末;

pub(super) fn 待って提示する(device: &ash::Device, queue: vk::Queue, 材料: &送信と提示の材料<'_>, 読み戻しの待機: 読み戻しの待機) -> 送信後の結末 {
    if let 読み戻しの待機::待つ = 読み戻しの待機 {
        // 安全性: 直前に送信した同じフェンスを待つ。読み戻しバッファへのコピー完了をホストが読む前に保証するため、
        // 通常経路と異なりここで同期的に待機する(判断9: GPU同期を伴うためスモーク用途)。
        if let Err(誤り) = unsafe { device.wait_for_fences(&[材料.描画完了フェンス], true, u64::MAX) } {
            return 送信後の結末::送信後に失敗(誤り.into());
        }
    }
    let スワップチェーン一覧: Vec<vk::SwapchainKHR> = 材料.画像一覧.iter().map(|画像| 画像.swapchain).collect();
    let 画像添字一覧: Vec<u32> = 材料.画像一覧.iter().map(|画像| 画像.画像添字.gpu境界用u32()).collect();
    let 提示待機セマフォ一覧: Vec<vk::Semaphore> = 材料.画像一覧.iter().map(|画像| 画像.提示セマフォ).collect();
    let 提示id一覧: Vec<u64> = 材料.画像一覧.iter().map(|画像| 画像.提示id.unwrap_or(0)).collect();
    let mut 結果一覧 = vec![vk::Result::SUCCESS; 材料.画像一覧.len()];
    let 基本情報 = vk::PresentInfoKHR::default()
        .wait_semaphores(&提示待機セマフォ一覧)
        .swapchains(&スワップチェーン一覧)
        .image_indices(&画像添字一覧)
        .results(&mut 結果一覧);
    // IDを付けるのは実表示時刻を計測しているときだけである。IDを付けない経路では連結自体を行わない。0のIDはそのスワップチェーンへIDを付けないことを表す。
    let 呼び出しの結果 = if 材料.画像一覧.iter().any(|画像| 画像.提示id.is_some()) {
        let mut 提示id情報 = vk::PresentIdKHR::default().present_ids(&提示id一覧);
        // 安全性: 提示セマフォはこの送信のsignal対象で、GPU側の描画完了後にシグナルされる。連結した提示ID情報とID配列はこの呼び出しの間スタック上で生存する。
        unsafe { 材料.loader.queue_present(queue, &基本情報.push_next(&mut 提示id情報)) }
    } else {
        // 安全性: 提示セマフォはこの送信のsignal対象で、GPU側の描画完了後にシグナルされる。
        unsafe { 材料.loader.queue_present(queue, &基本情報) }
    };
    結末を読む(呼び出しの結果, &結果一覧)
}

/// スワップチェーンごとの結果から結末を組む。陳腐化と劣化はそのスワップチェーンの提示劣化に畳み、それ以外の失敗はフレームの失敗にする。
/// 呼び出しそのものが陳腐化以外の失敗を返し、スワップチェーンごとの結果に失敗が無いときも、フレームの失敗にする。
fn 結末を読む(呼び出しの結果: ash::prelude::VkResult<bool>, 結果一覧: &[vk::Result]) -> 送信後の結末 {
    let mut 提示劣化一覧 = Vec::with_capacity(結果一覧.len());
    for 結果 in 結果一覧 {
        match *結果 {
            vk::Result::SUCCESS => 提示劣化一覧.push(false),
            vk::Result::SUBOPTIMAL_KHR | vk::Result::ERROR_OUT_OF_DATE_KHR => 提示劣化一覧.push(true),
            誤り => return 送信後の結末::送信後に失敗(誤り.into()),
        }
    }
    match 呼び出しの結果 {
        Ok(_) | Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => 送信後の結末::提示まで成功 { 提示劣化一覧 },
        Err(誤り) => 送信後の結末::送信後に失敗(誤り.into()),
    }
}
