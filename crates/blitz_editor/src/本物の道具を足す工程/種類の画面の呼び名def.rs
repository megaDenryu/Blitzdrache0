//! @explain @contract 種類の画面の呼び名: ファイルの種類を利用者へ見せる名前。種類を見分ける鍵(`ファイルの種類の名前`)とは別の値であり、画面の語を替えても鍵と保存したデータは替わらない。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::{作って開ける種類の名前, 画面に出す値, 画面の文};

/// @proof @explain 種類の画面の呼び名とは、ファイルの種類を利用者へ見せる名前(「シーンのファイル」など)のことである。種類を見分ける鍵とは別の値である。層6が表の行に定数で持つ。層4の `作って開ける種類の名前` は、具体の種類を知らない層4が同じ呼び名を運ぶための型であり、この値から `to作って開ける種類の名前` で作る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 種類の画面の呼び名(&'static str);

impl M不変Data for 種類の画面の呼び名 {}
impl MValueObject for 種類の画面の呼び名 {}

impl 種類の画面の呼び名 {
    pub(crate) const fn from定数(表記: &'static str) -> Self {
        Self(表記)
    }

    pub(crate) fn 表記(self) -> &'static str {
        self.0
    }

    /// @explain 種類のメニューの行と「すべての機能」の一覧に出す名前にする。
    pub(crate) fn to作って開ける種類の名前(self) -> 作って開ける種類の名前 {
        作って開ける種類の名前::from表記(self.0.to_owned())
    }
}

/// @contract 種類の画面の呼び名は、利用者がそのまま読んでよい値なので、画面の文へ入れてよい。
impl 画面に出す値 for 種類の画面の呼び名 {
    fn to画面の文(&self) -> 画面の文 {
        画面の文::from定数(self.0)
    }
}
