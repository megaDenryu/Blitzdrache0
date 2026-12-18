//! @explain つながりCommand: 人物定義のつながりの相手の List を変えるコマンド。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_editor_core::操作の名前;

use crate::{つながりの相手の番号, 人物の名前, 人物の識別子, 空でない文字列};

/// @explain @contract つながりCommandとは、人物定義のつながりの相手を足す・変える・消す・動かす操作を、名前と欄を持つ値で表したもののことである。番号が List の範囲の外のときは、確認で断る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum つながりCommand {
    相手を足す {
        /// @contract 足した相手が持つ番号。いまの相手の数と同じなら末尾へ足し、それより大きければ断る。
        位置: つながりの相手の番号,
        相手: 人物の識別子,
        名前の控え: Option<人物の名前>,
        関係: Option<空でない文字列>,
    },
    /// @explain @contract つながりの相手の名前の控えと関係を置き換える。相手の識別子は変えない。
    相手を変える {
        番号: つながりの相手の番号,
        /// @explain 新しい名前の控え。無しは名前の控えを書かないことを表す。
        名前の控え: Option<人物の名前>,
        /// @explain 新しい関係。無しは関係を書かないことを表す。
        関係: Option<空でない文字列>,
    },
    相手を消す {
        番号: つながりの相手の番号,
    },
    相手を動かす {
        番号: つながりの相手の番号,
        先の番号: つながりの相手の番号,
    },
}

impl M不変Data for つながりCommand {}
impl MStateMachineCommandInput for つながりCommand {}
impl MCommand for つながりCommand {}

impl つながりCommand {
    /// @purpose 取り消しとやり直しのメニューに出す、利用者が読んで何が戻るか分かる操作の名前。
    pub fn 操作の名前(&self) -> 操作の名前 {
        操作の名前::from文字列(match self {
            Self::相手を足す { .. } => "つながりの相手を足す",
            Self::相手を変える { .. } => "つながりの相手を変える",
            Self::相手を消す { .. } => "つながりの相手を消す",
            Self::相手を動かす { .. } => "つながりの相手を動かす",
        })
    }
}
