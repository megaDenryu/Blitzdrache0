//! @explain @contract 三角形の通し番号: 三角形の列(値を持つ三角形List・UVの三角形List)の中の位置で三角形を指す番号。面の順と扇の順を保つ。
//! 作るメソッドは親のモジュール(`値を持つ三角形List` と、その子の `UVの三角形List`)にしか見えないので、番号は必ずどちらかの列の中の位置から作られる。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in super::super) struct 三角形の通し番号(usize);

impl M不変Data for 三角形の通し番号 {}
impl MValueObject for 三角形の通し番号 {}

impl 三角形の通し番号 {
    pub(super) fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    // @explain 三角形の列の中の位置。三角形の通し番号から、その三角形を作った元の面を参照するときに使う。
    pub(in super::super) fn 添字(self) -> usize {
        self.0
    }
}
