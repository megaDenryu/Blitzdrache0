//! @explain プロフィールCommand: 人物定義のプロフィールの設定・口調・劇薬の種を変えるコマンド。動機は `動機Command` が変える。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_editor_core::操作の名前;

use crate::人物定義の書き換えdef::プロフィールの書き換え;
use crate::{人物定義の書き換え, 改行を含まない文字列, 空でない文字列};

/// @explain @contract プロフィールCommandとは、人物定義のプロフィールの設定・口調・劇薬の種のどれか1つを変える操作を、名前と欄を持つ値で表したもののことである。プロフィールの操作は人物定義の状態に依らず、確認で断られない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum プロフィールCommand {
    設定を変える {
        /// @explain 新しい設定。無しは設定を書かないことを表す。
        設定: Option<空でない文字列>,
    },
    口調を変える {
        /// @explain 新しい口調。無しは口調を書かないことを表す。
        口調: Option<空でない文字列>,
    },
    劇薬の種を変える {
        /// @explain 新しい劇薬の種。無しは劇薬の種を書かないことを表す。
        劇薬の種: Option<改行を含まない文字列>,
    },
}

impl M不変Data for プロフィールCommand {}
impl MStateMachineCommandInput for プロフィールCommand {}
impl MCommand for プロフィールCommand {}

impl プロフィールCommand {
    /// @purpose 取り消しとやり直しのメニューに出す、利用者が読んで何が戻るか分かる操作の名前。
    pub fn 操作の名前(&self) -> 操作の名前 {
        操作の名前::from文字列(match self {
            Self::設定を変える { .. } => "設定を変える",
            Self::口調を変える { .. } => "口調を変える",
            Self::劇薬の種を変える { .. } => "劇薬の種を変える",
        })
    }

    // @explain @contract プロフィールの書き換えにする。人物定義の状態を読まないので、失敗しない。
    pub(crate) fn to書き換え(&self) -> 人物定義の書き換え {
        人物定義の書き換え::fromプロフィール(match self {
            Self::設定を変える { 設定 } => プロフィールの書き換え::設定を置き換える(設定.clone()),
            Self::口調を変える { 口調 } => プロフィールの書き換え::口調を置き換える(口調.clone()),
            Self::劇薬の種を変える { 劇薬の種 } => プロフィールの書き換え::劇薬の種を置き換える(劇薬の種.clone()),
        })
    }
}
