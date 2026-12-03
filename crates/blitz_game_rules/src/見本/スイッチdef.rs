//! スイッチ: 見本のゲームの物の型。部分木から集めた物の欄を持ち、扉のエディターで結ぶ参照の欄が指す。

use blitz_component_behavior::部分木から集めた物のハンドル;
use blitz_design::M不変Data;
use blitz_game_derive::ゲームの物の型;

use super::札;

/// スイッチとは、見本のゲームの物の型であり、部分木のパーツの札を集めた物を1つ受け取る物のことである。
#[derive(Debug, Clone, ゲームの物の型)]
#[不変の識別子("見本/スイッチ")]
pub struct スイッチ {
    #[旧名("札")]
    部分木の札: 部分木から集めた物のハンドル<札>,
}

impl M不変Data for スイッチ {}

impl スイッチ {
    /// 部分木のパーツの札を集めた物。
    pub fn 部分木の札(&self) -> 部分木から集めた物のハンドル<札> {
        self.部分木の札
    }
}
