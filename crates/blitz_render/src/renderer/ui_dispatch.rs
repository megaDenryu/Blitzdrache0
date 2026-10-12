//! 開発用UI描画データ(公開API)から、このフレームぶんの`vulkan::frame::UI描画入力`を得る(判断33・34)。
//! 組み立ての判断(有効なメッシュの有無・メッシュ結合・テクスチャの部分の書き換えを写すか)は`UIリソース`が持ち、ここはメインのウインドウの描画先へ共有のUIの一式と確保係を渡す。

use super::レンダラー;
use crate::error::レンダラーError;
use crate::ui描画データ::UI描画データ;
use crate::vulkan;
use crate::vulkan::sync::フレームスロット添字;

impl レンダラー {
    /// 前提: このスロットの描画完了フェンスは待機済みであり、`Some`を返したフレームは必ずUIのパスを積む。
    pub(super) fn try_ui描画入力を組み立てる(&mut self, フレーム添字: フレームスロット添字, データ: Option<&UI描画データ>) -> Result<Option<vulkan::frame::UI描画入力>, レンダラーError> {
        let 確保係 = self.装置.資源の確保係を貸す();
        self.メインのウインドウの描画先.try_ui描画入力を組み立てる(&mut self.ui一式, &確保係, フレーム添字, データ)
    }
}
