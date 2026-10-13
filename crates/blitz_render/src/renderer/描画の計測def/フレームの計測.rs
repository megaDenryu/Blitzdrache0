//! 1フレームの記録の前後の決まった位置で計測を刻む操作。呼ばれるのは描画の入口の共通の前半(前の表示の待機とスロットのフェンス待機)と、
//! 3Dの描画とUIだけの描画の送信の後と、スワップチェーンの作り直しである。触れるのは描画の計測のフィールドだけである。

use ash::vk;

use super::{CPU区間時計, 描画の計測};
use crate::error::レンダラーError;
use crate::vulkan::frame::記録の実績;
use crate::vulkan::sync::フレームスロット添字;
use crate::vulkan::パス別gpu計測::パスのクエリの対応;

impl 描画の計測 {
    /// 前の表示を待って実表示時刻を記録し、CPU区間の計測が有効なら時計を刻み始める。実表示時刻を計るのはメインのウインドウだけであり、メインのウインドウを描かないフレームは`None`を受けて前の表示を待たない。
    /// 注意: CPU区間時計は前の表示を待った後に刻み始める。前の表示を待って止まった時間はCPU区間の表に現れず、観測ごとの停止時間msに残る。
    pub(in crate::renderer) fn try_前の表示を待ってcpu区間時計を始める(&mut self, メインのスワップチェーン: Option<vk::SwapchainKHR>) -> Result<Option<CPU区間時計>, レンダラーError> {
        if let Some(swapchain) = メインのスワップチェーン {
            self.実表示計測.try_表示を待って記録する(swapchain)?;
        }
        Ok(self.cpu区間計測.as_ref().map(|_| CPU区間時計::開始する()))
    }

    /// そのスロットの前回の描画のタイムスタンプを読む。読み取りはそのスロットの対応を消費するため、2度目の読み取りは同じ標本を積まない。
    pub(in crate::renderer) fn スロットのgpu計測を読み取る(&mut self, device: &ash::Device, スロット: フレームスロット添字) {
        if let Some(計測) = &mut self.gpu計測 {
            計測.読み取る(device, スロット);
        }
    }

    /// 3Dの描画を数える計器を、そのフレームの記録の前に空へ戻す。
    pub(in crate::renderer) fn 記録の計器を数え直す(&self) {
        self.記録の計器.数え直す();
    }

    /// 提示する描画に付ける提示IDを発番する。実表示計測が記録していないなら`None`。
    pub(in crate::renderer) fn 提示idを発番する(&mut self) -> Option<u64> {
        self.実表示計測.提示idを発番する()
    }

    /// UIだけの描画が積んだパスのクエリの対応を、そのスロットの次の読み取りのために覚える。
    pub(in crate::renderer) fn gpu計測の対応を記録する(&mut self, スロット: フレームスロット添字, 対応: Vec<パスのクエリの対応>) {
        if let Some(計測) = &mut self.gpu計測 {
            計測.直近マッピングを記録する(スロット, 対応);
        }
    }

    /// 送信した3Dの描画の実績(生成パスの本数とパスのクエリの対応とパスの並び)を記録し、CPU区間の時計を閉じて標本を積む。
    pub(in crate::renderer) fn 送信した描画の実績を記録する(&mut self, スロット: フレームスロット添字, 実績: 記録の実績, cpu区間時計: Option<CPU区間時計>) {
        self.生成パス数の記録.大気のベイク済み画像.記録する(実績.大気のベイク済み画像生成パス数);
        self.生成パス数の記録.間接照明.記録する(実績.間接照明生成パス数);
        self.gpu計測の対応を記録する(スロット, 実績.計測マッピング);
        self.パスの名前listの記録.差し替える(実績.パスの名前list);
        if let (Some(時計), Some(計測)) = (cpu区間時計, &mut self.cpu区間計測) {
            計測.記録する(時計.終了する());
        }
    }

    pub(in crate::renderer) fn スワップチェーンを作り直した(&mut self) {
        self.実表示計測.スワップチェーンを作り直した();
    }
}
