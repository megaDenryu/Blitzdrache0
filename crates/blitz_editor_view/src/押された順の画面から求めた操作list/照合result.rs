//! @explain 照合Result: 1つのキーを操作にするか、部品へ届けず消すか、そのまま入力へ残すか。
use crate::{ショートカットキー, 画面から求めた操作};
use blitz_design::{MResult, MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 照合Result {
    操作あり(画面から求めた操作, ショートカットキー),
    入力から消す,
    入力へ残す,
}
impl M不変Data for 照合Result {}
impl MValueObject for 照合Result {}
impl MResult for 照合Result {}
