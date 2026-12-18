//! @explain 場面Command: 人物定義の会話の場面の List と、場面の条件・居場所・様子を変えるコマンド。会話の行は `会話の行Command` が変える。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_editor_core::操作の名前;

use crate::{会話の場面, 場所の名前, 場面の条件, 場面の番号, 空でない文字列};

/// @explain @contract 場面Commandとは、人物定義の会話の場面を足す・消す・動かす操作と、場面の条件・居場所・様子を変える操作を、名前と欄を持つ値で表したもののことである。番号が List の範囲の外のときは、確認で断る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 場面Command {
    場面を足す {
        /// @contract 足した場面が持つ番号。いまの場面の数と同じなら末尾へ足し、それより大きければ断る。
        位置: 場面の番号,
        場面: 会話の場面,
    },
    場面を消す {
        番号: 場面の番号,
    },
    場面を動かす {
        番号: 場面の番号,
        先の番号: 場面の番号,
    },
    場面の条件を変える {
        番号: 場面の番号,
        条件: 場面の条件,
    },
    場面の居場所を変える {
        番号: 場面の番号,
        /// @explain 新しい居場所。無しは居場所を書かないことを表す。
        居場所: Option<場所の名前>,
    },
    場面の様子を変える {
        番号: 場面の番号,
        /// @explain 新しい様子。無しは様子を書かないことを表す。
        様子: Option<空でない文字列>,
    },
}

impl M不変Data for 場面Command {}
impl MStateMachineCommandInput for 場面Command {}
impl MCommand for 場面Command {}

impl 場面Command {
    /// @purpose 取り消しとやり直しのメニューに出す、利用者が読んで何が戻るか分かる操作の名前。
    pub fn 操作の名前(&self) -> 操作の名前 {
        操作の名前::from文字列(match self {
            Self::場面を足す { .. } => "場面を足す",
            Self::場面を消す { .. } => "場面を消す",
            Self::場面を動かす { .. } => "場面を動かす",
            Self::場面の条件を変える { .. } => "場面の条件を変える",
            Self::場面の居場所を変える { .. } => "場面の居場所を変える",
            Self::場面の様子を変える { .. } => "場面の様子を変える",
        })
    }
}
