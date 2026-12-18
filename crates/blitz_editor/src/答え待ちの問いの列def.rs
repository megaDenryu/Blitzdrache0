//! @explain @contract @purpose @see 答え待ちの問いの列: 答え待ちの問いの持ち主が持つ、利用者の答えを待っている断られた保存の問いの列。先頭の問いを画面へ出し、答えたら外す。
//! 1つのファイルにつき問いは高々1つであり、同じファイルがまた断られたら、前の問いを置き換える。問いの相手のファイルを閉じたか別のファイルに置き換えたか、保存済みになったときは、呼び出し側が `残すものだけにする` で外す。
//! 状態を持つ型であり、持ち主は答え待ちの問いの持ち主の1か所なので、設計解釈マーカーを付けない。使う者が増えたら(Web から答える窓口など)、読む操作と答える操作をこの型へ足す。
//! 参照: `_doc/設計/開いているファイルが外で動いたときの扱いの実装の設計.md`「判断 E7」。

use blitz_editor_view::外の書き換えの問いの表示;
use blitz_editor_view::画面に出す値;

use crate::答え待ちの問いdef::答え待ちの問い;

/// @proof @contract 答え待ちの問いの列とは、利用者の答えを待っている断られた保存の問いを、積んだ順に並べたもののことである。初めは空である。
#[derive(Debug, Default)]
pub(crate) struct 答え待ちの問いの列 {
    問いlist: Vec<答え待ちの問い>,
}

impl 答え待ちの問いの列 {
    /// @explain 問いを列へ積む。同じ相手の問いが既にあれば、その場所で置き換える。
    pub(crate) fn 積む(&mut self, 問い: 答え待ちの問い) {
        match self.問いlist.iter_mut().find(|既にある問い| 既にある問い.相手() == 問い.相手()) {
            Some(既にある問い) => *既にある問い = 問い,
            None => self.問いlist.push(問い),
        }
    }

    pub(crate) fn 空か(&self) -> bool {
        self.問いlist.is_empty()
    }

    pub(crate) fn 先頭(&self) -> Option<&答え待ちの問い> {
        self.問いlist.first()
    }

    pub(crate) fn take先頭(&mut self) -> Option<答え待ちの問い> {
        if self.問いlist.is_empty() { None } else { Some(self.問いlist.remove(0)) }
    }

    /// @explain 列の問いを全部、積んだ順に渡し、空にする。
    pub(crate) fn take全部(&mut self) -> Vec<答え待ちの問い> {
        std::mem::take(&mut self.問いlist)
    }

    /// @explain @purpose 条件に当たる問いだけを残す。相手のファイルが無くなった問いと、保存できて断りが意味を失った問いを外すために使う。
    pub(crate) fn 残すものだけにする(&mut self, 残すか: impl Fn(&答え待ちの問い) -> bool) {
        self.問いlist.retain(|問い| 残すか(問い));
    }

    /// @explain 先頭の問いを、画面が出す値にする。先頭のほかの問いの件数を添える。空なら無い。
    pub(crate) fn 先頭の表示(&self) -> Option<外の書き換えの問いの表示> {
        let 先頭 = self.先頭()?;
        Some(外の書き換えの問いの表示::new(先頭.保存先().to画面の文(), 先頭.起きたこと(), self.問いlist.len() - 1))
    }
}
