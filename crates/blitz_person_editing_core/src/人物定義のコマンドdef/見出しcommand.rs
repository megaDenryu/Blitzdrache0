//! @explain 見出しCommand: 人物定義の見出し(識別子・名前・作者)を変えるコマンド。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_editor_core::操作の名前;

use crate::人物定義の書き換えdef::見出しの書き換え;
use crate::{人物の名前, 人物の識別子, 人物定義の書き換え, 空でない文字列};

/// @explain @contract 見出しCommandとは、人物定義の見出しの名前・作者・キャラのIDのどれか1つを変える操作を、名前と欄を持つ値で表したもののことである。見出しの操作は人物定義の状態に依らず、確認で断られない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 見出しCommand {
    名前を変える {
        名前: 人物の名前,
    },
    作者を変える {
        /// @explain 新しい作者。無しは作者を書かないことを表す。
        作者: Option<空でない文字列>,
    },
    /// @explain @coupled 見出しのキャラのIDを新しい識別子へ振り直す。名前を付けて保存のときに層3が適用する書き換えも、この操作である。
    キャラのIDを振り直す {
        新しい識別子: 人物の識別子,
    },
}

impl M不変Data for 見出しCommand {}
impl MStateMachineCommandInput for 見出しCommand {}
impl MCommand for 見出しCommand {}

impl 見出しCommand {
    /// @purpose 取り消しとやり直しのメニューに出す、利用者が読んで何が戻るか分かる操作の名前。
    pub fn 操作の名前(&self) -> 操作の名前 {
        操作の名前::from文字列(match self {
            Self::名前を変える { .. } => "名前を変える",
            Self::作者を変える { .. } => "作者を変える",
            Self::キャラのIDを振り直す { .. } => "キャラのIDを振り直す",
        })
    }

    // @explain @contract 見出しの書き換えにする。人物定義の状態を読まないので、失敗しない。
    pub(crate) fn to書き換え(&self) -> 人物定義の書き換え {
        人物定義の書き換え::from見出し(match self {
            Self::名前を変える { 名前 } => 見出しの書き換え::名前を置き換える(名前.clone()),
            Self::作者を変える { 作者 } => 見出しの書き換え::作者を置き換える(作者.clone()),
            Self::キャラのIDを振り直す { 新しい識別子 } => 見出しの書き換え::識別子を置き換える(新しい識別子.clone()),
        })
    }
}
