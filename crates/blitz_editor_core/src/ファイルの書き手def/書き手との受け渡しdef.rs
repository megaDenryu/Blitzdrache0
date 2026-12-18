//! @explain @contract ファイルの書き手(UI のスレッドの側)と書き手のスレッドの間で共有する受け渡し状態。待っている自動保存の仕事1つと、結果をまだ反映していない明示の保存(名前を付けて保存の書き換えを含む)と、書き手の終了指示と、書き手がまだ返していない失敗と、書き手が止まったかを持つ。
//! ロックの中で読み書きする値であり、ロックと条件変数は `受け渡し口` が持つ。代入と追加と取り出しだけで書き換えるので、ロックした側が panic しても中身は壊れない。

use blitz_design::{MValueObject, M不変Data};

use super::結果をまだ反映していない明示の保存def::結果をまだ反映していない明示の保存;
use super::自動保存の仕事def::自動保存の仕事;
use crate::{自動保存Error, 自動保存ErrorList};

pub(super) struct 書き手との受け渡し<書き換え> {
    次の仕事: Option<自動保存の仕事>,
    明示の保存: 結果をまだ反映していない明示の保存<書き換え>,
    終了指示: 書き手の終了指示,
    返していない失敗: 自動保存ErrorList, // 書き手が通知状態を通して得た失敗のうち、まだ UI のスレッドへ返していないもの。起きた順
    書き手が止まった: bool,              // 書き手のスレッドが panic で巻き戻るときだけ真にする
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum 書き手の終了指示 {
    #[default]
    続行,
    残りの仕事を終えて停止,
}
impl M不変Data for 書き手の終了指示 {}
impl MValueObject for 書き手の終了指示 {}

impl<書き換え> Default for 書き手との受け渡し<書き換え> {
    fn default() -> Self {
        Self {
            次の仕事: None,
            明示の保存: 結果をまだ反映していない明示の保存::default(),
            終了指示: 書き手の終了指示::default(),
            返していない失敗: 自動保存ErrorList::default(),
            書き手が止まった: false,
        }
    }
}

impl<書き換え> 書き手との受け渡し<書き換え> {
    // @explain 待っている自動保存の仕事を渡し、手元の次の仕事を空にする。
    pub(super) fn take次の仕事(&mut self) -> Option<自動保存の仕事> {
        self.次の仕事.take()
    }

    // @explain @contract 待っている自動保存の仕事を置き換える。前の仕事は先に `take次の仕事` で受け取る。
    pub(super) fn set次の仕事(&mut self, 仕事: 自動保存の仕事) {
        self.次の仕事 = Some(仕事);
    }

    pub(super) fn 明示の保存(&self) -> &結果をまだ反映していない明示の保存<書き換え> {
        &self.明示の保存
    }

    pub(super) fn 明示の保存mut(&mut self) -> &mut 結果をまだ反映していない明示の保存<書き換え> {
        &mut self.明示の保存
    }

    // @explain 書き手がまだ返していない失敗を全部渡し、返していない失敗の列を空にする。
    pub(super) fn take返していない失敗(&mut self) -> 自動保存ErrorList {
        std::mem::take(&mut self.返していない失敗)
    }

    // @explain 書き手の失敗を、まだ返していない失敗の末尾へ積む。
    pub(super) fn 失敗を積む(&mut self, 失敗: 自動保存Error) {
        self.返していない失敗 = std::mem::take(&mut self.返していない失敗).with失敗を足した(失敗);
    }

    // @explain 待っている仕事を書き終えたら終了するよう指示された状態にする。
    pub(super) fn set終了指示(&mut self, 指示: 書き手の終了指示) {
        self.終了指示 = 指示;
    }

    pub(super) fn 停止を指示されたか(&self) -> bool {
        self.終了指示 == 書き手の終了指示::残りの仕事を終えて停止
    }

    // @explain 書き手のスレッドが巻き戻るときに、止まった印を付ける。
    pub(super) fn set書き手が止まった(&mut self) {
        self.書き手が止まった = true;
    }

    pub(super) fn 書き手が止まったか(&self) -> bool {
        self.書き手が止まった
    }
}
