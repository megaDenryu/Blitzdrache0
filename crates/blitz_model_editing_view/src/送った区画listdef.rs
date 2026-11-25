use std::sync::Arc;

use crate::仮の区画を重ねた画像def::仮の区画を重ねた画像;
use blitz_model_editing_core::{区画の位置, 画像の区画, 画像の寸法};

/// 送った区画Listとは、送った画像の寸法と、最後に送った各位置の区画を格子の行順に保持する列のことである。
pub struct 送った区画List {
    寸法: 画像の寸法,
    区画list: Vec<Arc<画像の区画>>,
}

impl 送った区画List {
    /// 全体を送るときの各位置の区画を覚える。
    pub fn from画像(画像: 仮の区画を重ねた画像<'_>) -> Self {
        Self {
            寸法: 画像.寸法(),
            区画list: 画像.iter区画().map(|(_, 区画)| Arc::clone(区画)).collect(),
        }
    }

    /// 寸法が同じなら、前に送った区画と `Arc` が違う区画だけを順に返す。寸法が違えば `None` を返す(呼び出し側は全体を送り直す。同じ寸法の画像は同じ格子から作るため、行順と区画数が一致する)。
    pub fn iter違う区画<'列, '画素: '列>(&'列 mut self, 画像: 仮の区画を重ねた画像<'画素>) -> Option<impl Iterator<Item = 違う区画<'列, '画素>> + '列> {
        if self.寸法 != 画像.寸法() {
            return None;
        }
        Some(
            self.区画list
                .iter_mut()
                .zip(画像.iter区画())
                .filter_map(|(送った, (位置, 区画))| (!Arc::ptr_eq(送った, 区画)).then_some(違う区画 { 送った, 位置, 区画 })),
        )
    }
}

/// 違う区画とは、書き換える格子の位置と、送る区画と、送信成功時に更新する同じ位置の保持先への可変参照の組のことである。
pub struct 違う区画<'列, '画素> {
    送った: &'列 mut Arc<画像の区画>,
    位置: 区画の位置,
    区画: &'画素 Arc<画像の区画>,
}

impl<'画素> 違う区画<'_, '画素> {
    /// 書き換える格子の位置。
    pub fn 位置(&self) -> 区画の位置 {
        self.位置
    }

    /// この位置へ送る区画。
    pub fn 区画(&self) -> &'画素 Arc<画像の区画> {
        self.区画
    }

    /// 送信が成功した位置に保持している区画を、今回送った区画へ差し替える。
    pub fn set送った区画(self) {
        *self.送った = Arc::clone(self.区画);
    }
}
