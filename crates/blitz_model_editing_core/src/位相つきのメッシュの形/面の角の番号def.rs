//! 面の角の番号: メッシュの面の角の並びの中の添字。

use blitz_design::{MValueObject, M不変Data};

/// 面の角の番号とは、1つのメッシュの面の角の並び(面の並びの順に、各面の角の並びをたどった順)の中の、0から数えた添字のことである。そのメッシュの中でだけ使い、保存しない。別のメッシュの面の角は指さない。
/// 作れるのはこのクレートの内部だけであり、外部からはメッシュの面の角を順に取り出すメソッドから得る。面の番号・頂点の番号とは別の型であり、取り違えを型が止める。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 面の角の番号(usize);

impl M不変Data for 面の角の番号 {}
impl MValueObject for 面の角の番号 {}

impl 面の角の番号 {
    /// 並びの中の添字から面の角の番号を作る。クレート内部だけが使う。
    pub(crate) const fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    /// 面の角の番号を、並びの中の添字で読む。
    pub const fn 添字(&self) -> usize {
        self.0
    }
}
