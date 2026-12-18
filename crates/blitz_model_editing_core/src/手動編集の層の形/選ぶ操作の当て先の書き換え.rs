//! @explain 箱の中の「選ぶ」が覚えた当て先を、またいだ鏡の元の側へ移す。
use crate::選んだ要素;
use crate::鏡像::当て先の書き換え;

impl 選んだ要素 {
    // @explain 覚えた当て先を、書き換えでまたいだ鏡の元の側へ移した選んだ要素。
    #[must_use]
    pub(crate) fn with鏡像の側の当て先を元の側へ移した(&self, 書き換え: &mut 当て先の書き換え<'_>) -> Self {
        match self {
            Self::頂点(識別子set) => Self::頂点(識別子set.iter().map(|元| 書き換え.頂点を元の側へ移す(元)).collect()),
            Self::辺(両端set) => Self::辺(両端set.iter().map(|元| 書き換え.辺を元の側へ移す(元)).collect()),
            Self::面(識別子set) => Self::面(識別子set.iter().map(|元| 書き換え.面を元の側へ移す(元)).collect()),
        }
    }
}
