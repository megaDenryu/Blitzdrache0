//! 自動保存の書き手(UI のスレッドの側)と書き手のスレッドの間で共有する受け渡し状態。待っている仕事1つと、書き手の終了指示と、書き手がまだ返していない失敗を持つ。
//! ロックの中で読み書きする値であり、ロックとロックを取る順は `書き手と共有する自動保存` が持つ。代入と追加だけで書き換えるので、ロックした側が panic しても中身は壊れない。

use blitz_design::{MValueObject, M不変Data};

use super::自動保存の仕事def::自動保存の仕事;
use crate::{自動保存Error, 自動保存ErrorList};

#[derive(Default)]
pub(super) struct 自動保存の受け渡し {
    次の仕事: Option<自動保存の仕事>,
    終了指示: 書き手の終了指示,
    返していない失敗: 自動保存ErrorList, // 書き手が通知状態を通して得た失敗のうち、まだ UI のスレッドへ返していないもの。起きた順
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum 書き手の終了指示 {
    #[default]
    続行,
    残りの仕事の後の停止,
}
impl M不変Data for 書き手の終了指示 {}
impl MValueObject for 書き手の終了指示 {}

impl 自動保存の受け渡し {
    // 待っている仕事を渡し、受け渡し状態を空にする。
    pub(super) fn take次の仕事(&mut self) -> Option<自動保存の仕事> {
        self.次の仕事.take()
    }

    // 待っている仕事を置き換える。前の仕事は先に `take次の仕事` で受け取る。
    pub(super) fn set次の仕事(&mut self, 仕事: 自動保存の仕事) {
        self.次の仕事 = Some(仕事);
    }

    // 書き手がまだ返していない失敗を全部渡し、受け渡し状態を空にする。
    pub(super) fn take返していない失敗(&mut self) -> 自動保存ErrorList {
        std::mem::take(&mut self.返していない失敗)
    }

    // 書き手の失敗を、まだ返していない失敗の末尾へ積む。
    pub(super) fn 失敗を積む(&mut self, 失敗: 自動保存Error) {
        self.返していない失敗 = std::mem::take(&mut self.返していない失敗).with失敗を足した(失敗);
    }

    // 待っている仕事を書き終えたら終了するよう指示された状態にする。
    pub(super) fn set終了指示(&mut self, 指示: 書き手の終了指示) {
        self.終了指示 = 指示;
    }

    pub(super) fn 停止を指示されたか(&self) -> bool {
        self.終了指示 == 書き手の終了指示::残りの仕事の後の停止
    }
}
