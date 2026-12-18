//! @explain @purpose 止まった所Map: パネルが映しているプレハブの、いちばん外側のインスタンスごとの展開の止まった所の表。控えが `Arc` で持ち、木の一覧の描画が控えを複製せずに共有して読む。

use std::collections::BTreeMap;

use blitz_design::M共有される不変Data;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

use crate::ゲームオブジェクトの形list::いちばん外側のインスタンスの止まった所;

/// @explain 止まった所Mapとは、いちばん外側のインスタンスの識別子から、その止まった所への表のことである。作った後は変えず、`Arc` で共有して読む。既定の値は、インスタンスが1つも無い空の表である。
#[derive(Debug, Default)]
pub(crate) struct 止まった所Map {
    止まった所map: BTreeMap<ゲームオブジェクトの識別子, いちばん外側のインスタンスの止まった所>, // いちばん外側のインスタンスだけを載せる
}

impl M共有される不変Data for 止まった所Map {}

impl 止まった所Map {
    pub(crate) fn from止まった所list(止まった所list: impl IntoIterator<Item = (ゲームオブジェクトの識別子, いちばん外側のインスタンスの止まった所)>) -> Self {
        Self {
            止まった所map: 止まった所list.into_iter().collect(),
        }
    }

    /// @explain いちばん外側のインスタンスの止まった所。そのゲームオブジェクトがいちばん外側のインスタンスでなければ None を返す。
    pub(crate) fn find止まった所(&self, インスタンス: ゲームオブジェクトの識別子) -> Option<いちばん外側のインスタンスの止まった所> {
        self.止まった所map.get(&インスタンス).copied()
    }
}
