//! @explain @purpose @external @contract 送信が成った後の提示の工程。受け取るのは送信と提示の材料と読み戻しの待機が要るかどうか、返すのはそのフレームの`送信後の結末`である。
//!
//! 送信の局面と分けるのは、ここから先の失敗がGPUへコマンドを渡した後に起きるためであり、呼び出し元の後始末が変わる。
//! 全ウインドウのスワップチェーンを1回の提示の呼び出しへ並べ、スワップチェーンごとの結果を読む。スワップチェーンの陳腐化(`ERROR_OUT_OF_DATE_KHR`)を、そのスワップチェーンの提示劣化へ畳むのもこの工程が持つ。
//! 1つのウインドウが陳腐化しても、ほかのウインドウの提示は成る。
//! 画像が1枚のフレーム(ゲームのすべてのフレーム)は、列を確保せずスタックの1要素の配列で提示し、スワップチェーンごとの結果の配列も渡さず、提示劣化も列を確保せずに返す。
//! スワップチェーンが1つなら、提示の呼び出しの結果がそのスワップチェーンの結果そのものであるためである。

use ash::vk;

use super::types::読み戻しの待機;
use super::送信と提示の材料def::{提示する画像, 送信と提示の材料};
use super::送信後の結末def::送信後の結末;
use crate::要素が1つなら確保しないlist::要素が1つなら確保しないList;

pub(super) fn 待って提示する(device: &ash::Device, queue: vk::Queue, 材料: &送信と提示の材料<'_>, 読み戻しの待機: 読み戻しの待機) -> 送信後の結末 {
    if let 読み戻しの待機::待つ = 読み戻しの待機 {
        // @safety @purpose 安全性: 直前に送信した同じフェンスを待つ。読み戻しバッファへのコピー完了をホストが読む前に保証するため、
        // 通常経路と異なりここで同期的に待機する(判断9: GPU同期を伴うためスモーク用途)。
        if let Err(エラー) = unsafe { device.wait_for_fences(&[材料.描画完了フェンス], true, u64::MAX) } {
            return 送信後の結末::送信後に失敗(エラー.into());
        }
    }
    match 材料.画像一覧 {
        [画像] => 画像1枚を提示する(材料.loader, queue, 画像),
        画像一覧 => 並べて提示する(材料.loader, queue, 画像一覧),
    }
}

/// @explain 1枚の画像を、1要素の配列で提示する。劣化と陳腐化は提示劣化に畳み、それ以外の失敗はフレームの失敗にする。
fn 画像1枚を提示する(loader: &ash::khr::swapchain::Device, queue: vk::Queue, 画像: &提示する画像) -> 送信後の結末 {
    let スワップチェーン一覧 = [画像.swapchain];
    let 画像添字一覧 = [画像.画像添字.gpu境界用u32()];
    let 提示待機セマフォ一覧 = [画像.提示セマフォ];
    let 基本情報 = vk::PresentInfoKHR::default().wait_semaphores(&提示待機セマフォ一覧).swapchains(&スワップチェーン一覧).image_indices(&画像添字一覧);
    let 呼び出しの結果 = match 画像.提示id {
        Some(識別子) => {
            let 提示id一覧 = [識別子];
            let mut 提示id情報 = vk::PresentIdKHR::default().present_ids(&提示id一覧);
            // @safety 安全性: 提示セマフォはこの送信のsignal対象で、GPU側の描画完了後にシグナルされる。連結した提示ID情報とID配列はこの呼び出しの間スタック上で生存する。
            unsafe { loader.queue_present(queue, &基本情報.push_next(&mut 提示id情報)) }
        }
        // @safety 安全性: 提示セマフォはこの送信のsignal対象で、GPU側の描画完了後にシグナルされる。
        None => unsafe { loader.queue_present(queue, &基本情報) },
    };
    match 呼び出しの結果 {
        Ok(劣化) => 送信後の結末::提示まで成功 {
            提示劣化一覧: 要素が1つなら確保しないList::一つ(劣化),
        },
        Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => 送信後の結末::提示まで成功 {
            提示劣化一覧: 要素が1つなら確保しないList::一つ(true),
        },
        Err(エラー) => 送信後の結末::送信後に失敗(エラー.into()),
    }
}

/// @explain 2枚以上の画像を1回の提示の呼び出しへ並べ、スワップチェーンごとの結果を読む。
fn 並べて提示する(loader: &ash::khr::swapchain::Device, queue: vk::Queue, 画像一覧: &[提示する画像]) -> 送信後の結末 {
    let スワップチェーン一覧: Vec<vk::SwapchainKHR> = 画像一覧.iter().map(|画像| 画像.swapchain).collect();
    let 画像添字一覧: Vec<u32> = 画像一覧.iter().map(|画像| 画像.画像添字.gpu境界用u32()).collect();
    let 提示待機セマフォ一覧: Vec<vk::Semaphore> = 画像一覧.iter().map(|画像| 画像.提示セマフォ).collect();
    let 提示id一覧: Vec<u64> = 画像一覧.iter().map(|画像| 画像.提示id.unwrap_or(0)).collect();
    let mut 結果一覧 = vec![vk::Result::SUCCESS; 画像一覧.len()];
    let 基本情報 = vk::PresentInfoKHR::default()
        .wait_semaphores(&提示待機セマフォ一覧)
        .swapchains(&スワップチェーン一覧)
        .image_indices(&画像添字一覧)
        .results(&mut 結果一覧);
    // @purpose @contract IDを付けるのは実表示時刻を計測しているときだけである。IDを付けない経路では連結自体を行わない。0のIDはそのスワップチェーンへIDを付けないことを表す。
    let 呼び出しの結果 = if 画像一覧.iter().any(|画像| 画像.提示id.is_some()) {
        let mut 提示id情報 = vk::PresentIdKHR::default().present_ids(&提示id一覧);
        // @safety 安全性: 提示セマフォはこの送信のsignal対象で、GPU側の描画完了後にシグナルされる。連結した提示ID情報とID配列はこの呼び出しの間スタック上で生存する。
        unsafe { loader.queue_present(queue, &基本情報.push_next(&mut 提示id情報)) }
    } else {
        // @safety 安全性: 提示セマフォはこの送信のsignal対象で、GPU側の描画完了後にシグナルされる。
        unsafe { loader.queue_present(queue, &基本情報) }
    };
    結末を読む(呼び出しの結果, &結果一覧)
}

/// @explain @contract スワップチェーンごとの結果から結末を組む。陳腐化と劣化はそのスワップチェーンの提示劣化に畳み、それ以外の失敗はフレームの失敗にする。
/// 呼び出しそのものが陳腐化以外の失敗を返し、スワップチェーンごとの結果に失敗が無いときも、フレームの失敗にする。
fn 結末を読む(呼び出しの結果: ash::prelude::VkResult<bool>, 結果一覧: &[vk::Result]) -> 送信後の結末 {
    let mut 提示劣化一覧 = 要素が1つなら確保しないList::default();
    for 結果 in 結果一覧 {
        match *結果 {
            vk::Result::SUCCESS => 提示劣化一覧.末尾へ足す(false),
            vk::Result::SUBOPTIMAL_KHR | vk::Result::ERROR_OUT_OF_DATE_KHR => 提示劣化一覧.末尾へ足す(true),
            誤り => return 送信後の結末::送信後に失敗(誤り.into()),
        }
    }
    match 呼び出しの結果 {
        Ok(_) | Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => 送信後の結末::提示まで成功 { 提示劣化一覧 },
        Err(エラー) => 送信後の結末::送信後に失敗(エラー.into()),
    }
}
