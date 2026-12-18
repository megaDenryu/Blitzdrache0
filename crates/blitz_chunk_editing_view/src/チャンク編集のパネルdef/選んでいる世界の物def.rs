//! @explain @purpose 選択対象パネルが選んでいる世界の物と、その選択を持つ道具を表す。世界の木のゲームオブジェクトの選択は、「選択」の道具が持つ(「選択」のモードのクリックと木の一覧の行で選ぶため。消す・複製する・寄せる先も「選択」の道具が受け持つ)。

use blitz_chunk_editing_core::{見下ろし図::等高線の番号, 選んでいる配置情報};
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::道具の識別子;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

use crate::見下ろし図の編集::等高線の名乗り;
use crate::道路の編集::{道編集の名乗り, 道路点の指定};
use crate::{選択の名乗り, 配置情報の表示の組};

#[derive(Debug, Clone, PartialEq)]
pub enum 選んでいる世界の物 {
    配置情報(選んでいる配置情報),
    道路の点(道路点の指定),
    等高線の線(等高線の番号),
    /// @explain @contract 選んでいる世界の木のゲームオブジェクト(世界のインスタンス)。チャンクのゲームオブジェクトは選べない。
    世界の木のゲームオブジェクト(ゲームオブジェクトの識別子),
}

impl M不変Data for 選んでいる世界の物 {}
impl MValueObject for 選んでいる世界の物 {}

impl 選んでいる世界の物 {
    pub(super) fn 道具の識別子(&self) -> 道具の識別子 {
        match self {
            Self::配置情報(配置情報) => 配置情報の表示の組::持ち主の道具の名乗り(配置情報).識別子(),
            Self::道路の点(_) => 道編集の名乗り.識別子(),
            Self::等高線の線(_) => 等高線の名乗り.識別子(),
            Self::世界の木のゲームオブジェクト(_) => 選択の名乗り.識別子(),
        }
    }
}
