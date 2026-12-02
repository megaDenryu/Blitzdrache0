//! 層の番号: 層の行に出す、積み重ねの下から数えた位置。元の形の層が1である。
//! 番号の規則(操作の層の列の添字から番号への直し方)は、この型だけが持つ。層の行の番号も、層を足す位置の文の番号も、映している形の行の番号も、ここを通して作る。
//! 層の番号はファイルに保存しない。層を足すか消すと、その上の層の番号が変わる。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{元の形の層, 層の積み重ね, 層の識別子, 操作の層の添字};

/// 層の番号とは、積み重ねの下から数えた層の位置のことであり、元の形の層が1、操作の層の列の先頭の層が2である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 層の番号(usize);

impl M不変Data for 層の番号 {}
impl MValueObject for 層の番号 {}

impl 層の番号 {
    /// 元の形の層の番号。
    pub(crate) const fn 元の形() -> Self {
        Self(1)
    }

    /// 操作の層の列の添字(0から数えた位置)の層の番号。元の形の層が1なので、添字0の層は2になる。
    pub(crate) fn from操作の層の添字(添字: 操作の層の添字) -> Self {
        Self(添字.添字() + 2)
    }

    /// この番号の層の、操作の層の列の添字。元の形の層の番号なら None を返す。
    pub(crate) fn find操作の層の添字(self) -> Option<操作の層の添字> {
        self.0.checked_sub(2).map(操作の層の添字::from添字)
    }

    /// 積み重ねの中のその層の番号。積み重ねに無い層なら None を返す。
    pub(crate) fn find(積み重ね: &層の積み重ね, 層: 層の識別子) -> Option<Self> {
        if 層 == 元の形の層::識別子 {
            return Some(Self::元の形());
        }
        積み重ね.find操作の層の添字(層).map(Self::from操作の層の添字)
    }

    /// 積み重ねの一番上の層の番号。操作の層が1つも無ければ元の形の層の番号である。
    pub(crate) fn from積み重ねの一番上(積み重ね: &層の積み重ね) -> Self {
        積み重ね.操作の層list().len().checked_sub(1).map_or_else(Self::元の形, |添字| Self::from操作の層の添字(操作の層の添字::from添字(添字)))
    }

    /// 1つ上の層の番号。
    #[must_use]
    pub(crate) fn calc1つ上(self) -> Self {
        Self(self.0 + 1)
    }

    /// 画面へ出す番号の文字。
    pub(crate) fn 表記(self) -> String {
        self.0.to_string()
    }
}
