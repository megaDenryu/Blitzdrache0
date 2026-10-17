//! 今の道具の引き方: 登録した道具List が、押し下げを受けた道具と今の編集モードから、並びの中の道具を引く局面。
//! 押し下げを受けた道具があればそれが今の道具であり、無ければ今の編集モードの道具である。

use blitz_chunk_editing_view::チャンク編集のパネル;

use super::super::編集の道具def::編集の道具;
use super::登録した道具List;

impl 登録した道具List {
    // 今の道具の並びの中の位置。押し下げを受けた道具があればそれ、無ければ今の編集モードの道具である。
    pub(super) fn 今の道具の位置(&self, パネル: &チャンク編集のパネル) -> Option<usize> {
        self.押し下げを受けた道具.or_else(|| self.並び.iter().position(|道具| 道具.名乗り().識別子() == パネル.モード()))
    }

    pub(super) fn 押し下げを受けた道具の参照(&self) -> Option<&dyn 編集の道具> {
        self.押し下げを受けた道具.and_then(|位置| self.並び.get(位置)).map(|道具| &**道具)
    }
}
