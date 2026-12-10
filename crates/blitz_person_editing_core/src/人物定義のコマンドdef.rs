//! 人物定義を変える1回の操作。道具の通信の変換がコマンドの素データから作り、確認と適用は `編集できるファイル` の実装が行う。
//!
//! 操作は、見出し・プロフィール・動機・つながり・場面・会話の行の6つの領域ごとの列挙に分かれ、人物定義Commandはその6つを選択肢に持つ。操作を足すときは、その領域の列挙と、領域の確認(`人物定義の編集def`)だけを触る。
//! 画面の1操作が1つのコマンドになり、取り消しの1回分になる。場面・会話の行・つながりの相手は、List の中での番号(0から数える)で指す。3つの番号の型は、このモジュールが持つ。
//! 新しく作る識別子はコマンドが運ぶ。適用は時刻と乱数を読まないため、やり直しが同じ結果になる。画面の状態だけを変える操作(表示の切り替え・場面を選ぶなど)はコマンドにしない。

#[path = "人物定義のコマンドdef/つながりcommand.rs"]
mod つながりcommand;
#[path = "人物定義のコマンドdef/つながりの相手の番号def.rs"]
mod つながりの相手の番号def;
#[path = "人物定義のコマンドdef/プロフィールcommand.rs"]
mod プロフィールcommand;
#[path = "人物定義のコマンドdef/会話の種類kind.rs"]
mod 会話の種類kind;
#[path = "人物定義のコマンドdef/会話の行command.rs"]
mod 会話の行command;
#[path = "人物定義のコマンドdef/会話の行の番号def.rs"]
mod 会話の行の番号def;
#[path = "人物定義のコマンドdef/動機command.rs"]
mod 動機command;
#[path = "人物定義のコマンドdef/場面command.rs"]
mod 場面command;
#[path = "人物定義のコマンドdef/場面の番号def.rs"]
mod 場面の番号def;
#[path = "人物定義のコマンドdef/見出しcommand.rs"]
mod 見出しcommand;

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_editor_core::操作の名前;

pub use つながりcommand::つながりCommand;
pub use つながりの相手の番号def::つながりの相手の番号;
pub use プロフィールcommand::プロフィールCommand;
pub use 会話の種類kind::会話の種類Kind;
pub use 会話の行command::会話の行Command;
pub use 会話の行の番号def::会話の行の番号;
pub use 動機command::動機Command;
pub use 場面command::場面Command;
pub use 場面の番号def::場面の番号;
pub use 見出しcommand::見出しCommand;

/// 人物定義Commandとは、人物定義を変える1回の操作を、領域ごとのコマンドの選択肢で表したもののことである。番号が List の範囲の外のとき、名指した変える手が動機に無いとき、動機の核を消すのに変える手が残るときなどは、確認で断る。
/// 欄を無しにする操作は、その欄を書かない状態にする。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 人物定義Command {
    /// 見出し(名前・作者・キャラのID)を変える。
    見出し(見出しCommand),
    /// プロフィール(設定・口調・劇薬の種)を変える。
    プロフィール(プロフィールCommand),
    /// 動機(核と変える手)を変える。
    動機(動機Command),
    /// つながりの相手の List を変える。
    つながり(つながりCommand),
    /// 会話の場面の List と、場面の条件・居場所・様子を変える。
    場面(場面Command),
    /// 場面の会話の行を変える。
    会話の行(会話の行Command),
}

impl M不変Data for 人物定義Command {}
impl MStateMachineCommandInput for 人物定義Command {}
impl MCommand for 人物定義Command {}

impl 人物定義Command {
    /// 取り消しとやり直しのメニューに出す、利用者が読んで何が戻るか分かる操作の名前。
    pub fn 操作の名前(&self) -> 操作の名前 {
        match self {
            Self::見出し(コマンド) => コマンド.操作の名前(),
            Self::プロフィール(コマンド) => コマンド.操作の名前(),
            Self::動機(コマンド) => コマンド.操作の名前(),
            Self::つながり(コマンド) => コマンド.操作の名前(),
            Self::場面(コマンド) => コマンド.操作の名前(),
            Self::会話の行(コマンド) => コマンド.操作の名前(),
        }
    }
}
