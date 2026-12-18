//! @explain @see ツールバーの構成の変更: 全部の機能の一覧の行の右クリック(固定する・外す)と、ツールバーのボタンの右クリック(外す・左へ・右へ)が求める、ツールバーの構成の変え方(説明書「2.2 すべての機能とツールバー」)。
use blitz_design::{MValueObject, M不変Data};

use crate::画面から求めた操作;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ツールバーの構成の変更 {
    固定する(画面から求めた操作),
    外す(画面から求めた操作),
    左へ動かす(画面から求めた操作),
    右へ動かす(画面から求めた操作),
}
impl M不変Data for ツールバーの構成の変更 {}
impl MValueObject for ツールバーの構成の変更 {}
