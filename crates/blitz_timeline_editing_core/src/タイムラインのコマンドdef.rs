//! @explain @contract @see タイムラインを変える1回の操作。パネルはこのコマンドだけを作り、タイムラインの形を直に書き換えない。確認と適用は `編集できるファイル` の実装が行う。
//!
//! 操作は、変える対象のトラック・クリップ・シグナルごとに3つのコマンドの型に分かれ、合わせて11の操作を持つ。クリップとシグナルの種類の名前とデータを変える操作は持たない。登録する種類がまだ無いためである。これとは別に、名前を付けて保存するときだけに使う、アセットの識別子を振り直す操作を持つ。
//! 参照: `_doc/設計/演出のタイムラインの実装の設計.md` の「単位の境目の契約」。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_editor_core::アセットの識別子;

use crate::{クリップCommand, シグナルCommand, トラックCommand};

/// @explain @contract タイムラインCommandとは、タイムラインのトラック・クリップ・シグナルを変える1回の操作を、変える対象ごとのコマンドで表したもののことである。名指した番号が範囲の外のときと、重なるクリップ・始まりが終わりより前でないクリップを作るときは、確認で断る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum タイムラインCommand {
    トラック(トラックCommand),
    クリップ(クリップCommand),
    シグナル(シグナルCommand),
    /// @explain @purpose タイムラインのファイル自身のアセットの識別子を、新しい識別子に置き換える。名前を付けて保存するときに、新しい保存先のファイルへ新しい識別子を振る。履歴に積まれない。
    アセットの識別子を振り直す {
        /// @explain 新しいアセットの識別子。タイムラインのファイルの種類が乱数から作って渡す。
        新しい識別子: アセットの識別子,
    },
}

impl M不変Data for タイムラインCommand {}
impl MStateMachineCommandInput for タイムラインCommand {}
impl MCommand for タイムラインCommand {}

impl タイムラインCommand {
    /// @explain 取り消しとやり直しのメニューに出す操作の名前。
    pub fn 操作の名前(&self) -> &'static str {
        match self {
            Self::トラック(コマンド) => コマンド.操作の名前(),
            Self::クリップ(コマンド) => コマンド.操作の名前(),
            Self::シグナル(コマンド) => コマンド.操作の名前(),
            Self::アセットの識別子を振り直す { .. } => "アセットの識別子を振り直す",
        }
    }
}
