//! 照合した結果: 1つのキーを操作にするか、部品へ届けず消すか、そのまま入力へ残すか。
use crate::画面から求めた操作;
use blitz_design::{M不変データ, M値オブジェクト, M結果};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 照合した結果 {
    操作を求めた(画面から求めた操作),
    入力から消す,
    入力へ残す,
}
impl M不変データ for 照合した結果 {}
impl M値オブジェクト for 照合した結果 {}
impl M結果 for 照合した結果 {}
