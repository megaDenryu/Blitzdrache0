//! ブラシの光線の範囲Kind: ウェイトを塗る道具がブラシの当たりを取るときの、カーソルを通る光線を欄の中だけで求めるか、ストロークを続けるために欄の外まで求めるかの区別。
//! ウェイトを塗る道具とブラシの輪の控えの両方が使う。ブラシの輪の控えが親モジュールの非公開の型を読むと親子が循環するため、どちらからも読める子のモジュールに置く。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::視線の光線;

use super::super::道具が読むもの;

/// ブラシの光線の範囲Kindとは、通常の当たり判定を行う欄の中だけか、ストロークを続けるために欄の外まで含めるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ブラシの光線の範囲Kind {
    欄の中,
    欄の外も含む,
}

impl M不変Data for ブラシの光線の範囲Kind {}
impl MValueObject for ブラシの光線の範囲Kind {}

impl ブラシの光線の範囲Kind {
    /// 範囲に合わせて、カーソルを通る光線を計算する。
    pub(super) fn calcカーソルを通る光線(self, 読む: 道具が読むもの<'_>) -> Option<視線の光線> {
        読む.findカーソルを通る光線(matches!(self, Self::欄の外も含む))
    }
}
