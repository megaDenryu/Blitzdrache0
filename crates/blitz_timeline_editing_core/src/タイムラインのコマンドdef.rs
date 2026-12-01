//! タイムラインを変える1回の操作。パネルはこのコマンドだけを作り、タイムラインの形を直に書き換えない。確かめと適用は `編集できるファイル` の実装が行う。
//!
//! 操作は、変える対象のトラック・クリップ・シグナルごとに3つのコマンドの型に分かれ、合わせて11の操作を持つ。クリップとシグナルの種類の名前とデータを変える操作は持たない。登録する種類がまだ無いためである。
//! 参照: `_doc/設計/演出のタイムラインの実装の設計.md` の「単位の境目の契約」。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};

use crate::{クリップCommand, シグナルCommand, トラックCommand};

/// タイムラインCommandとは、タイムラインのトラック・クリップ・シグナルを変える1回の操作を、変える対象ごとのコマンドで表したもののことである。名指した番号が範囲の外のときと、重なるクリップ・始まりが終わりより前でないクリップを作るときは、確かめで断る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum タイムラインCommand {
    /// トラックを足す・消す・名前を変える・並べ替える。
    トラック(トラックCommand),
    /// クリップを置く・動かす・長さを変える・消す。
    クリップ(クリップCommand),
    /// シグナルを置く・動かす・消す。
    シグナル(シグナルCommand),
}

impl M不変Data for タイムラインCommand {}
impl MStateMachineCommandInput for タイムラインCommand {}
impl MCommand for タイムラインCommand {}

impl タイムラインCommand {
    /// 取り消しとやり直しのメニューに出す操作の名前。
    pub fn 操作の名前(&self) -> &'static str {
        match self {
            Self::トラック(コマンド) => コマンド.操作の名前(),
            Self::クリップ(コマンド) => コマンド.操作の名前(),
            Self::シグナル(コマンド) => コマンド.操作の名前(),
        }
    }
}
