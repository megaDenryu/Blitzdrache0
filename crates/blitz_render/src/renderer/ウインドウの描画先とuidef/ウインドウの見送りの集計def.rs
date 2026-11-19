//! ウインドウの見送りの集計。ウインドウの描画先とUIのウインドウごとの段(描画の始まり・矩形の確定・画像の取得)が、見送ったウインドウを覚えて段の結末を返すために使う。
//! 読み戻すフレームはメインのウインドウの先頭の視点か提示画像を読み戻すため、メインのウインドウを見送るならフレームごと見送る。ほかのウインドウを見送ってもほかのウインドウには描き、描くウインドウが1つも残らない段は最初の見送り理由で見送る。
//! 3つの段がこの規則を同じ形で持っていたため、規則を1か所に置く値にした。

use std::ops::ControlFlow;

use crate::renderer::ウインドウの描画先の表def::ウインドウの描画先の場所;
use crate::vulkan::readback::読み戻し対象;
use crate::描画結果def::見送り理由;

/// ウインドウの見送りの集計とは、1つのウインドウごとの段の読み戻し要求と、その段で見送ったウインドウの最初の見送り理由を持ち、ウインドウを見送ってよいかと段の結末を答える値のことである。
pub(in crate::renderer) struct ウインドウの見送りの集計 {
    読み戻し要求: Option<読み戻し対象>,
    最初の見送り理由: Option<見送り理由>,
}

impl ウインドウの見送りの集計 {
    pub(in crate::renderer) fn from読み戻し要求(読み戻し要求: Option<読み戻し対象>) -> Self {
        Self {
            読み戻し要求, 最初の見送り理由: None
        }
    }

    /// そのウインドウを見送ったことを覚える。読み戻すフレームのメインのウインドウは見送れないため、フレームごと見送る理由を`Break`で返す。
    pub(in crate::renderer) fn ウインドウを見送る(&mut self, 在りか: ウインドウの描画先の場所, 理由: 見送り理由) -> ControlFlow<見送り理由> {
        if 在りか.受ける読み戻し要求(self.読み戻し要求).is_some() {
            return ControlFlow::Break(理由);
        }
        self.最初の見送り理由.get_or_insert(理由);
        ControlFlow::Continue(())
    }

    /// 段を終えて、描くウインドウが1つも残らなければ、最初の見送り理由(覚えていなければスワップチェーン再構築中)で見送る。
    pub(in crate::renderer) fn into段の結果<T>(self, 残った一覧: Vec<T>) -> ControlFlow<見送り理由, Vec<T>> {
        if 残った一覧.is_empty() {
            return ControlFlow::Break(self.最初の見送り理由.unwrap_or(見送り理由::スワップチェーン再構築中));
        }
        ControlFlow::Continue(残った一覧)
    }
}
