use blitz_editor_view::道具の識別子;

use super::地形の道具def::地形の道具;
use crate::{ブラシの設定, 材質のブラシの設定};

/// @contract 地形の道具の区画の材料とは、地形の道具の区画とシーンのファイルの項目を組むために、編集モードと2つのブラシの設定を1つにまとめた値のことである。3つは常に揃って渡される。
#[derive(Debug, Clone, Copy)]
pub(super) struct 地形の道具の区画の材料 {
    モード: 道具の識別子,
    ブラシ: ブラシの設定,
    材質のブラシ: 材質のブラシの設定,
}

impl 地形の道具の区画の材料 {
    pub(super) fn new(モード: 道具の識別子, ブラシ: ブラシの設定, 材質のブラシ: 材質のブラシの設定) -> Self {
        Self { モード, ブラシ, 材質のブラシ }
    }

    pub(super) fn モード(&self) -> 道具の識別子 {
        self.モード
    }

    pub(super) fn ブラシ(&self) -> ブラシの設定 {
        self.ブラシ
    }

    pub(super) fn 材質のブラシ(&self) -> 材質のブラシの設定 {
        self.材質のブラシ
    }

    /// @explain 今の編集モードが地形の道具のどれかなら、その道具を返す。
    pub(super) fn find選んでいる道具(&self) -> Option<地形の道具> {
        地形の道具::findモードの道具(self.モード)
    }
}
