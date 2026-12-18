//! @explain @purpose @contract UIだけの描画の作業領域。UIだけの描画が、提示画像を取得してUIを組み立てたメインでないウインドウの並びと、送信と提示へ渡す提示する画像の並びを、確保した容量ごとにフレームをまたいで持ち続ける。
//! どちらも借用を持たない値の並びである。UIだけの描画は空の並びを受け取って値を積み、提示した後に空にして書き戻す。ウインドウの数が変わらない限り、2フレーム目からはどちらもヒープを確保しない。
//! 失敗したフレームで書き戻さなかった列は捨てられ、次のフレームが改めて確保する。失敗の後はレンダラーを破棄する約束であり、書き戻す経路を全部の分岐へ通すより手間が小さいためである。
//! `描くウインドウの作業領域`がこの値を欄に持つ。分けた型にするのは、UIだけの描画の借りた値(`UIだけの描画のウインドウの側`)が3Dの描画の列を借りないためである。

use super::super::ウインドウの描画先の表def::UIだけを描くウインドウ;
use crate::vulkan::frame::提示する画像;

#[derive(Default)]
pub(in crate::renderer) struct UIだけの描画の作業領域 {
    uiだけを描くウインドウlist: Vec<UIだけを描くウインドウ>, // 提示画像を取得してUIを組み立てたメインでないウインドウ
    提示する画像list: Vec<提示する画像>,                     // 送信と提示へ渡す全ウインドウの提示する画像
}

impl UIだけの描画の作業領域 {
    pub(in crate::renderer) fn take_uiだけを描くウインドウlist(&mut self) -> Vec<UIだけを描くウインドウ> {
        std::mem::take(&mut self.uiだけを描くウインドウlist)
    }

    pub(in crate::renderer) fn take提示する画像list(&mut self) -> Vec<提示する画像> {
        std::mem::take(&mut self.提示する画像list)
    }

    /// @explain 提示し終えた2つの列を、空にして書き戻す。
    pub(in crate::renderer) fn set使い終えたlist(&mut self, mut uiだけを描くウインドウlist: Vec<UIだけを描くウインドウ>, mut 提示する画像list: Vec<提示する画像>) {
        uiだけを描くウインドウlist.clear();
        提示する画像list.clear();
        self.uiだけを描くウインドウlist = uiだけを描くウインドウlist;
        self.提示する画像list = 提示する画像list;
    }
}
