//! @explain 手動編集の層: 箱の中の操作の列を持つ、操作の層の中身の1つ。

use blitz_design::{MValueObject, M不変Data};

use crate::箱の中の操作;

/// @explain @contract @purpose 手動編集の層とは、人が手で行った操作を、行った順に覚えた、箱の中の操作の列のことである。操作の層の中身の4種類の枠の1つであり、1つの層にまとまる。
/// 作ったときは空であり(`Default`)、操作は末尾へ足す。足した操作の番号(箱の中の操作の番号)は変わらない。数値を変えるコマンドで箱の中身を丸ごと置き換えない(取り消しの材料が箱の中身の全部になり、操作の列を差し戻せなくなるため)。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 手動編集の層 {
    操作list: Vec<箱の中の操作>,
}

impl M不変Data for 手動編集の層 {}
impl MValueObject for 手動編集の層 {}

impl 手動編集の層 {
    // @explain 箱の中の操作の列から箱を作る。保存の形から読むときと、箱へ操作を足す書き換えが使う。箱の中の操作どうしに、箱を作るときに検査する条件は無い。
    pub(crate) fn from操作list(操作list: Vec<箱の中の操作>) -> Self {
        Self { 操作list }
    }

    /// @explain @contract 箱の中の操作の列。行った順であり、この列の添字が箱の中の操作の番号である。
    pub fn 操作list(&self) -> &[箱の中の操作] {
        &self.操作list
    }

    // @explain 末尾へ操作を1つ足した箱。足した操作の番号は、足す前の操作の数である。
    #[must_use]
    pub(crate) fn with操作を末尾へ足した(mut self, 操作: 箱の中の操作) -> Self {
        self.操作list.push(操作);
        self
    }

    // @explain @contract 最後の操作を除いた箱と、除いた操作。前提: 箱は操作を1つ以上持つ(コマンドの確認と、適用が返す逆の書き換えが満たす)。破れていればプログラムの誤りとして panic する。
    pub(crate) fn with最後の操作を除いた(mut self) -> (Self, 箱の中の操作) {
        match self.操作list.pop() {
            Some(除いた操作) => (self, 除いた操作),
            None => panic!("操作を持たない手動編集の層から最後の操作を除けない(破れたのはバグである)"),
        }
    }

    // @explain @contract 最後の操作を別の操作へ置き換えた箱と、置き換える前の操作。前提: 箱は操作を1つ以上持つ(コマンドの確認と、適用が返す逆の書き換えが満たす)。破れていればプログラムの誤りとして panic する。
    pub(crate) fn with最後の操作を置き換えた(mut self, 操作: 箱の中の操作) -> (Self, 箱の中の操作) {
        match self.操作list.pop() {
            Some(前の操作) => {
                self.操作list.push(操作);
                (self, 前の操作)
            }
            None => panic!("操作を持たない手動編集の層の最後の操作を置き換えられない(破れたのはバグである)"),
        }
    }
}
