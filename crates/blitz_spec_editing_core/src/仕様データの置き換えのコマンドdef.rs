//! @explain 仕様データの全体置換と部分変更。どちらも既存の取り消し履歴で扱う。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};

use crate::{仕様データ, 仕様データの部分変更, 仕様行の差し替え};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 仕様データの置き換えCommand {
    置き換える(仕様データ),
    部分を変える(Vec<仕様データの部分変更>),
    /// @explain バリアントの行を差し替え、自動 ID を振り直す。
    行を差し替える(仕様行の差し替え),
}

impl M不変Data for 仕様データの置き換えCommand {}
impl MStateMachineCommandInput for 仕様データの置き換えCommand {}
impl MCommand for 仕様データの置き換えCommand {}

impl 仕様データの置き換えCommand {
    pub fn new(新しい仕様データ: 仕様データ) -> Self {
        Self::置き換える(新しい仕様データ)
    }
}
