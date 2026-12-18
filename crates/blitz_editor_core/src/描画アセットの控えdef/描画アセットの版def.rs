//! @explain @purpose 描画が控えた内容を、後で同じ内容として借りるための版。編集中の内容は開いている編集ファイルの更新番号で、保存した内容は控えに記録した時点の変更番号で見分ける。

use crate::{アセットの識別子, 開いている編集ファイルの識別子, 開いている編集ファイルの識別子と更新番号};
use blitz_design::{MValueObject, M不変Data};

/// @explain 描画の控えの変更番号とは、描画アセットの控えが結果を記録するか捨てるたびに1つ進める、増える一方の番号のことである。控えた結果は、記録した時点の番号を持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct 描画の控えの変更番号(u64);
impl M不変Data for 描画の控えの変更番号 {}
impl MValueObject for 描画の控えの変更番号 {}

impl 描画の控えの変更番号 {
    pub(crate) fn calc次の番号(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

/// @explain 描画アセットの版とは、編集中のファイルのその時点の内容か、控えに記録した保存内容かを見分ける値のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 描画アセットの版 {
    /// @contract 更新番号を戻さない編集中のファイル。
    編集中(開いている編集ファイルの識別子と更新番号),
    /// @contract 控えから捨てるまで変わらない保存内容。
    保存した内容(アセットの識別子, 描画の控えの変更番号),
}
impl M不変Data for 描画アセットの版 {}
impl MValueObject for 描画アセットの版 {}

impl 描画アセットの版 {
    /// @explain 編集中の画像の差し替えなど、編集の履歴と結ぶ必要があるときだけ読む。
    pub fn 編集中のファイル(self) -> Option<開いている編集ファイルの識別子> {
        match self {
            Self::編集中(組) => Some(組.識別子()),
            Self::保存した内容(..) => None,
        }
    }
}

/// @explain @purpose 描画の控えの版とは、描画アセットの控えの中身が最後に変わった時点のことである。中身を列挙せずに、描くために使える保存内容が替わったかを比べるために使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 描画の控えの版(描画の控えの変更番号);
impl M不変Data for 描画の控えの版 {}
impl MValueObject for 描画の控えの版 {}

impl 描画の控えの版 {
    pub(crate) fn from変更番号(番号: 描画の控えの変更番号) -> Self {
        Self(番号)
    }
}
