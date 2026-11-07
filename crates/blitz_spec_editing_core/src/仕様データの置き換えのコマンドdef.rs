//! 仕様データの置き換えのコマンド: 仕様編集のただ1つのコマンド。編集ファイルの中身を、検証済みの新しい仕様データへまるごと置き換える。
//! ファイル保管型の道具は、利用者の1つの操作ごとに、ブラウザが最後に映したファイルへその操作を当てた新しいファイルを送る(設計書の規則2)。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};

use crate::仕様データ;

/// 仕様データの置き換えCommandとは、仕様編集の編集ファイルの中身を、検証済みの新しい仕様データへまるごと置き換える、ただ1つのコマンドのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 仕様データの置き換えCommand {
    /// 編集ファイルの中身を、持っている仕様データへまるごと置き換える。
    置き換える(仕様データ),
}

impl M不変Data for 仕様データの置き換えCommand {}
impl MStateMachineCommandInput for 仕様データの置き換えCommand {}
impl MCommand for 仕様データの置き換えCommand {}

impl 仕様データの置き換えCommand {
    /// 置き換えた後の仕様データから作る。
    pub fn new(新しい仕様データ: 仕様データ) -> Self {
        Self::置き換える(新しい仕様データ)
    }

    pub(crate) fn 新しい仕様データ(&self) -> &仕様データ {
        match self {
            Self::置き換える(新しい仕様データ) => 新しい仕様データ,
        }
    }
}
