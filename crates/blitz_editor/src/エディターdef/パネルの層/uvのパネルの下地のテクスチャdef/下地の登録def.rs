use super::{
    UVの下地の参照先,
    uvの下地の画素::{to画素の並び, to画素の位置},
};
use blitz_display::アプリのウインドウdef::再描画の要求;
use blitz_model_editing_view::{仮の区画を重ねた画像, 送った区画List};
use sengen_egui::差し替えられるテクスチャ;

/// 下地の登録とは、登録したテクスチャとその参照先、寸法、各位置に実際に送った区画の組のことである。
pub(super) struct 下地の登録 {
    pub(super) 参照先: UVの下地の参照先,
    pub(super) テクスチャ: 差し替えられるテクスチャ,
    pub(super) 送った区画list: 送った区画List,
}

impl 下地の登録 {
    pub(super) fn 違う区画を送る(&mut self, 参照先: UVの下地の参照先, 画像: 仮の区画を重ねた画像<'_>) -> Option<再描画の要求> {
        // 64 × 64 × 4 バイトを192区画で最大3 MiB。4 MiB の書き込み元に他の UI 用の1 MiB を残す。
        const 描画1回の区画の上限: usize = 192;
        let mut 違う区画 = self.送った区画list.iter違う区画(画像)?;
        let mut 画素 = Vec::new();
        for 差分の区画 in 違う区画.by_ref().take(描画1回の区画の上限) {
            let 区画 = 差分の区画.区画();
            画素.clear();
            画素.reserve(区画.画素().len());
            for 色 in 区画.画素().chunks_exact(4) {
                画素.extend_from_slice(&[色[0], 色[1], 色[2], u8::MAX]);
            }
            if let Err(理由) = self.テクスチャ.一部を差し替える(to画素の位置(差分の区画.位置()), to画素の並び(区画.寸法(), &画素)) {
                panic!("同じ寸法の画像から切った区画が下地の外へ出た: {理由}");
            }
            差分の区画.set送った区画();
        }
        self.参照先 = 参照先;
        Some(if 違う区画.next().is_some() { 再描画の要求::直ちに } else { 再描画の要求::要求なし })
    }
}
