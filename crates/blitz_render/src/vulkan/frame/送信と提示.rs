//! @explain @purpose セッション型のうち「閉じて送信し提示する」局面: 積み込みを閉じ、synchronization2で送信し、送信を境にしたフレームの結末を組み立てる。
//! 提示の工程は`present`が持つ。
//!
//! 返す型を2段にするのは、送信の前と後で失敗の意味が変わるためである。送信へ到達しなかった失敗は`Err`であり、
//! そのフレームはGPUへ何も渡していない。送信が成った後の失敗は`送信後の結末`に載せ、呼び出し元が資源表世代の保持を
//! 記録してから失敗を返せるようにする。

use ash::vk;

use super::present;
use super::session::フレームのGPU命令を積むコマンドバッファ;
use super::types::読み戻しの待機;
use super::送信と提示の材料def::{提示する画像, 送信と提示の材料};
use super::送信後の結末def::送信後の結末;
use crate::error::レンダラーError;
use crate::vulkan::gpu命令の積み先::積み込みを開始したコマンドバッファ;

impl フレームのGPU命令を積むコマンドバッファ<'_> {
    /// @contract `Err`は送信へ到達しなかったことだけを表す。呼び出し元はこの区別で、そのフレームが資源表世代を保持したかどうかを決める。
    pub(crate) fn try_積み終えて送信し提示する(self, 材料: &送信と提示の材料<'_>, 読み戻しの待機: 読み戻しの待機) -> Result<送信後の結末, レンダラーError> {
        let 結果 = self.try_閉じて送信し提示する(材料, 読み戻しの待機);
        self.環境().送信し終えた1本を数える();
        結果
    }

    fn try_閉じて送信し提示する(&self, 材料: &送信と提示の材料<'_>, 読み戻しの待機: 読み戻しの待機) -> Result<送信後の結末, レンダラーError> {
        // @contract フレームのGPU時間の終わりは、どのグラフの終端のバリアよりも後、積み終える前に書く。
        self.フレームの終わりを書く();
        let 積み先 = self.積み先();
        // @safety 安全性: command_bufferは積み込み開始済みで、これが対応するend呼び出しである。
        unsafe { 積み先.論理デバイス().end_command_buffer(積み先.コマンドバッファ())? };
        self.try_送信する(材料)?;
        Ok(present::待って提示する(積み先.論理デバイス(), self.環境().送信先のキュー(), 材料, 読み戻しの待機))
    }

    /// @explain @purpose 送信は、どのウインドウの画像の取得も待ち、どのウインドウの提示セマフォも知らせる。
    /// 画像が1枚のフレーム(ゲームのすべてのフレーム)は、セマフォの情報の列を確保せずスタックの1要素の配列で渡す。
    fn try_送信する(&self, 材料: &送信と提示の材料<'_>) -> Result<(), レンダラーError> {
        match 材料.画像一覧 {
            [画像] => self.try_セマフォを並べて送信する(材料.描画完了フェンス, &[取得の待機(画像)], &[提示の知らせ(画像)]),
            画像一覧 => {
                let 待機セマフォ情報: Vec<vk::SemaphoreSubmitInfo<'_>> = 画像一覧.iter().map(取得の待機).collect();
                let 通知セマフォ情報: Vec<vk::SemaphoreSubmitInfo<'_>> = 画像一覧.iter().map(提示の知らせ).collect();
                self.try_セマフォを並べて送信する(材料.描画完了フェンス, &待機セマフォ情報, &通知セマフォ情報)
            }
        }
    }

    /// @contract 注意: フェンスの無信号化からqueue_submit2までの間で失敗すると、そのフェンスは誰もシグナルしないまま残る。
    /// 次に同じフレームスロットを待つ側は永久に返らないため、この区間の失敗は回復できない。呼び出し元はフレームループを畳んで終える。
    fn try_セマフォを並べて送信する(&self, 描画完了フェンス: vk::Fence, 待機セマフォ情報: &[vk::SemaphoreSubmitInfo<'_>], 通知セマフォ情報: &[vk::SemaphoreSubmitInfo<'_>]) -> Result<(), レンダラーError> {
        let 積み先 = self.積み先();
        let コマンド情報 = [vk::CommandBufferSubmitInfo::default().command_buffer(積み先.コマンドバッファ())];
        let submit_info = vk::SubmitInfo2::default().wait_semaphore_infos(待機セマフォ情報).command_buffer_infos(&コマンド情報).signal_semaphore_infos(通知セマフォ情報);

        let device = 積み先.論理デバイス();
        // @contract @safety 注意: フェンスの無信号化を送信の直前に置く。フレームの準備の途中で失敗すると送信へ到達せず、
        // 先に無信号化していたフェンスは永久にsignalされない。次に同じスロットを使う待機がそこで止まる。
        // 安全性: このフェンスはこのフレームの先頭で待機済みであり、待機から送信までの間に誰も使わない。
        unsafe { device.reset_fences(&[描画完了フェンス])? };
        // @safety 安全性: command_bufferは命令を積み終えている。描画完了フェンスは直前で無信号化済みで、GPU完了検知に使う唯一の待機対象。
        unsafe { device.queue_submit2(self.環境().送信先のキュー(), &[submit_info], 描画完了フェンス)? };
        Ok(())
    }
}

/// @explain その画像の取得が済むまで、色の添付の出力を待たせる待機。
fn 取得の待機(画像: &提示する画像) -> vk::SemaphoreSubmitInfo<'static> {
    vk::SemaphoreSubmitInfo::default().semaphore(画像.取得セマフォ).stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)
}

/// @explain 送信のすべての命令が終わったら、その画像の提示へ知らせる通知。
fn 提示の知らせ(画像: &提示する画像) -> vk::SemaphoreSubmitInfo<'static> {
    vk::SemaphoreSubmitInfo::default().semaphore(画像.提示セマフォ).stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
}
