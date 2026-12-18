use blitz_editor_view::道具の識別子;

use super::地形の道具def::地形の道具;
use crate::{ブラシの設定, 材質のブラシの設定};

/// @contract 地形の道具の区画の材料とは、地形の道具の区画とシーンのファイルの項目を組むために、編集モードから求めた選んでいる地形の道具と、2つのブラシの設定を1つにまとめた値のことである。3つは常に揃って渡される。
#[derive(Debug, Clone, Copy)]
pub(super) struct 地形の道具の区画の材料 {
    選んでいる道具: Option<地形の道具>,
    ブラシ: ブラシの設定,
    材質のブラシ: 材質のブラシの設定,
}

impl 地形の道具の区画の材料 {
    pub(super) fn new(モード: 道具の識別子, ブラシ: ブラシの設定, 材質のブラシ: 材質のブラシの設定) -> Self {
        Self {
            選んでいる道具: 地形の道具::findモードの道具(モード),
            ブラシ,
            材質のブラシ,
        }
    }

    pub(super) fn ブラシ(&self) -> ブラシの設定 {
        self.ブラシ
    }

    pub(super) fn 材質のブラシ(&self) -> 材質のブラシの設定 {
        self.材質のブラシ
    }

    pub(super) fn 選んでいる道具(&self) -> Option<地形の道具> {
        self.選んでいる道具
    }
}
