//! @explain @contract @see 行の開閉: 木の一覧の行が、子を持たないか、子を持って開いているか、子を持って閉じているかの区別。
//! 子を持たない行には、開いているかの区別に意味が無い。この型は、意味の無い組(子を持たず、開いている)を作れないようにする。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 行の開閉 {
    子なし,
    開いている,
    閉じている,
}

impl M不変Data for 行の開閉 {}
impl MValueObject for 行の開閉 {}

impl 行の開閉 {
    /// @explain 子を持つか(子の列が空でないか)と、閉じている行の集まりに入っているかから決める。
    pub(super) fn from子を持つかと閉じているか(子を持つか: bool, 閉じているか: bool) -> Self {
        match (子を持つか, 閉じているか) {
            (false, _) => Self::子なし,
            (true, false) => Self::開いている,
            (true, true) => Self::閉じている,
        }
    }

    /// @explain 子の行を出すか。子を持たなければ出す子が無いので偽である。
    pub(super) fn 子の行を出すか(self) -> bool {
        self == Self::開いている
    }
}
