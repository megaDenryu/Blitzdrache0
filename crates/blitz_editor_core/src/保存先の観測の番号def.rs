//! @explain @purpose @see 保存先の観測の番号。外の様子を調べるたびに、保存先の大きさか最終更新時刻(ファイルが無いことを含む)が前回調べたときと違えば進み、開いた・保存した・読み直した後の最初の調査でも進む。
//! 層6 は、同じ観測の番号で読み直しを試し直さないために、この番号を覚えて比べる。番号は同じ開いているファイルの中でだけ比べられる。
//! 参照: `_doc/設計/開いているファイルが外で動いたときの扱いの実装の設計.md`「判断 E2」「判断 E5」。

use blitz_design::{MValueObject, M不変Data};

/// @proof 保存先の観測の番号とは、外の様子を調べたときに保存先の大きさか最終更新時刻が前回調べたときと違うたびに進む、開いているファイルごとの番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 保存先の観測の番号(u64);

impl M不変Data for 保存先の観測の番号 {}
impl MValueObject for 保存先の観測の番号 {}

impl 保存先の観測の番号 {
    // @explain まだ一度も調べていないときの番号。
    pub(crate) fn zero() -> Self {
        Self(0)
    }

    // @explain 次の観測の番号。
    #[must_use]
    pub(crate) fn 次の番号(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}
