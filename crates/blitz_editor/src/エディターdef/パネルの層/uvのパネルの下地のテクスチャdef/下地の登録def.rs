use std::sync::Arc;
use blitz_display::アプリのウインドウdef::再描画の要求;
use blitz_model_editing_core::{区画の位置, 画像の区画, 画像の寸法};
use blitz_model_editing_view::送った区画の列;
use sengen_egui::差し替えられるテクスチャ;
use super::{UVの下地の参照先, uvの下地の画素::{to画素の位置, to不透明な画素}};

/// 下地の登録とは、登録したテクスチャとその参照先、寸法、各位置に実際に送った区画の組のことである。
pub(super) struct 下地の登録 {
    pub(super) 参照先: UVの下地の参照先,
    pub(super) 寸法: 画像の寸法,
    pub(super) テクスチャ: 差し替えられるテクスチャ,
    pub(super) 送った: 送った区画の列,
}

impl 下地の登録 {
    pub(super) fn 違う区画を送る<'画素>(&mut self, 今: impl Iterator<Item = (区画の位置, &'画素 Arc<画像の区画>)>) -> 再描画の要求 {
        // 64 × 64 × 4 バイトを192区画で最大3 MiB。4 MiB の書き込み元に他の UI 用の1 MiB を残す。
        const 一描画の区画の上限: usize = 192;
        let (今回, 要求) = {
            let mut 違い = self.送った.iter違う区画(今);
            let 今回: Vec<_> = 違い.by_ref().take(一描画の区画の上限).collect();
            let 要求 = if 違い.next().is_some() { 再描画の要求::直ちに } else { 再描画の要求::要求なし };
            (今回, 要求)
        };
        let mut 画素 = Vec::new();
        for (添字, 位置, 区画) in 今回 {
            画素.clear();
            画素.reserve(区画.画素().len());
            for 色 in 区画.画素().chunks_exact(4) {
                画素.extend_from_slice(&[色[0], 色[1], 色[2], u8::MAX]);
            }
            if let Err(理由) = self.テクスチャ.一部を差し替える(to画素の位置(位置), to不透明な画素(区画.寸法(), &画素)) {
                panic!("同じ寸法の画像から切った区画が下地の外へ出た: {理由}");
            }
            self.送った.送った区画を覚える(添字, Arc::clone(区画));
        }
        要求
    }
}
