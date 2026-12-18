//! @explain 動機Command: 人物定義のプロフィールの動機(核と変える手)を変えるコマンド。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_editor_core::操作の名前;

use crate::{変える手Kind, 空でない文字列};

/// @explain @contract 動機Commandとは、人物定義の動機の核と変える手を変える操作を、名前と欄を持つ値で表したもののことである。動機が無いとき、名指した変える手が動機に無いとき、動機の核を消すのに変える手が残るときなどは、確認で断る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 動機Command {
    /// @explain @contract 動機の核を変える。動機が無ければ、変える手を持たない動機を作る。核を無しにすると動機ごと消すが、変える手が残るときは断る。
    動機の核を変える {
        /// @explain 新しい核。無しは動機を書かないことを表す。
        核: Option<空でない文字列>,
    },
    /// @contract 動機に変える手を足す。動機が無いときと、同じ種類の手がすでにあるときは断る。
    変える手を足す {
        手: 変える手Kind,
        中身: 空でない文字列,
    },
    /// @contract 動機の変える手の中身を変える。動機にその手が無いときは断る。
    変える手の中身を変える {
        手: 変える手Kind,
        中身: 空でない文字列,
    },
    /// @contract 動機の変える手を消す。動機にその手が無いときは断る。
    変える手を消す {
        手: 変える手Kind,
    },
}

impl M不変Data for 動機Command {}
impl MStateMachineCommandInput for 動機Command {}
impl MCommand for 動機Command {}

impl 動機Command {
    /// @purpose 取り消しとやり直しのメニューに出す、利用者が読んで何が戻るか分かる操作の名前。
    pub fn 操作の名前(&self) -> 操作の名前 {
        操作の名前::from文字列(match self {
            Self::動機の核を変える { .. } => "動機の核を変える",
            Self::変える手を足す { .. } => "変える手を足す",
            Self::変える手の中身を変える { .. } => "変える手の中身を変える",
            Self::変える手を消す { .. } => "変える手を消す",
        })
    }
}
