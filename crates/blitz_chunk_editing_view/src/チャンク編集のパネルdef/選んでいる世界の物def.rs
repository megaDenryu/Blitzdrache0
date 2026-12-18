
use blitz_chunk_editing_core::見下ろし図::等高線の番号;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::道具の識別子;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

use crate::見下ろし図の編集::等高線の名乗り;
use crate::選択の名乗り;

#[derive(Debug, Clone, PartialEq)]
pub enum 選んでいる世界の物 {
    等高線の線(等高線の番号),
    /// @explain @contract 選んでいる世界の木のゲームオブジェクト(世界のインスタンス)。チャンクのゲームオブジェクトは選べない。
    世界の木のゲームオブジェクト(ゲームオブジェクトの識別子),
    世界のファイル,
}

impl M不変Data for 選んでいる世界の物 {}
impl MValueObject for 選んでいる世界の物 {}

impl 選んでいる世界の物 {
    pub(super) fn 道具の識別子(&self) -> 道具の識別子 {
        match self {
            Self::等高線の線(_) => 等高線の名乗り.識別子(),
            Self::世界の木のゲームオブジェクト(_) | Self::世界のファイル => 選択の名乗り.識別子(),
        }
    }
}
