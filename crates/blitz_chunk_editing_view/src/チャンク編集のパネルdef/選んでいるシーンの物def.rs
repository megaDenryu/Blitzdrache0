use blitz_chunk_editing_core::見下ろし図::等高線の番号;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::道具の識別子;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

use crate::見下ろし図の編集::等高線の名乗り;
use crate::選択の名乗り;

#[derive(Debug, Clone, PartialEq)]
pub enum 選んでいるシーンの物 {
    等高線の線(等高線の番号),
    /// @explain @contract 選んでいるシーン構造のゲームオブジェクト(シーンのインスタンス)。チャンクのゲームオブジェクトは選べない。
    シーン構造のゲームオブジェクト(ゲームオブジェクトの識別子),
    シーンのファイル,
}

impl M不変Data for 選んでいるシーンの物 {}
impl MValueObject for 選んでいるシーンの物 {}

impl 選んでいるシーンの物 {
    pub(super) fn 道具の識別子(&self) -> 道具の識別子 {
        match self {
            Self::等高線の線(_) => 等高線の名乗り.識別子(),
            Self::シーン構造のゲームオブジェクト(_) | Self::シーンのファイル => 選択の名乗り.識別子(),
        }
    }
}
