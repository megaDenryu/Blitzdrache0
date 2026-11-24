//! 筆の光線の範囲Kind: ウェイトを塗る道具が筆の当たりを取るときの、カーソルを通る光線を欄の中だけで求めるか、一筆を続けるために欄の外まで求めるかの区別。
//! ウェイトを塗る道具と筆の輪の控えの両方が使う。筆の輪の控えが親の私有の型を読むと親子が循環するため、どちらからも読める子のモジュールに置く。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::視線の光線;

use super::super::道具が読むもの;

/// 筆の光線の範囲Kindとは、通常の当たりを取る欄内と、一筆を続けるため欄外まで指す範囲の区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 筆の光線の範囲Kind {
    欄の中,
    欄の外も含む,
}

impl M不変Data for 筆の光線の範囲Kind {}
impl MValueObject for 筆の光線の範囲Kind {}

impl 筆の光線の範囲Kind {
    /// 範囲に合わせて、カーソルを通る光線を計算する。
    pub(super) fn calc範囲に合わせたカーソルを通る光線(self, 読む: 道具が読むもの<'_>) -> Option<視線の光線> {
        読む.findカーソルを通る光線(matches!(self, Self::欄の外も含む))
    }
}
