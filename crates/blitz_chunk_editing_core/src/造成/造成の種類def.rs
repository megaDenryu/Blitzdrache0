//! @explain 造成の種類ごとに必要な量だけを持つ。半径と押し当てた場所は造成の押し当てが共通に持つ。
use crate::{一回に削る高さ, 一回に盛る高さ, 水平にする高さ};
use blitz_design::{MValueObject, M不変Data};

/// @explain 造成の種類とは、1回の押し当ての計算方法と、その方法に固有の高さの量の選択肢である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 造成の種類 {
    /// @explain 中心からの距離で弱めた量を足す。
    盛る(一回に盛る高さ),
    /// @explain 中心からの距離で弱めた量を引く。
    削る(一回に削る高さ),
    /// @explain 押し当てる前の範囲内の平均へ近づける。
    平す,
    /// @explain 押し当てごとの目標高さへ近づける。
    水平にする(水平にする高さ),
}
impl M不変Data for 造成の種類 {}
impl MValueObject for 造成の種類 {}
