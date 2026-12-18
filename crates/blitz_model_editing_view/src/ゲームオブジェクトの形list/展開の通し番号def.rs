//! @explain @contract @purpose @see 展開の通し番号: インスタンスの展開で、展開した形を展開した順(いちばん外側のインスタンスの先行順、その中は参照先の先行順)に0から振った番号。描く側が、展開した形の描画束の番号を、この番号から決める。
//! 同じ形を2つのインスタンスが置いても、番号は重ならない。展開でたどるノードの数の上限(65,536)より大きくならないので、2^32 未満に収まる。
//! 参照: `_doc/設計/プレハブのインスタンスの実装の設計.md` の決め5の「描画束の番号」と契約4。

use blitz_design::{MValueObject, M不変Data};

/// @explain 展開の通し番号とは、1つのインスタンスの展開の中で、展開した形を展開した順に0から数えた番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 展開の通し番号(u32);

impl M不変Data for 展開の通し番号 {}
impl MValueObject for 展開の通し番号 {}

impl 展開の通し番号 {
    /// @explain @contract 先に並べた展開した形の数を、次に並べる形の番号にする。数が 2^32 以上なら無い(展開でたどるノードの数の上限より大きいので、たどる側が先に止まる)。
    pub(super) fn from先に並べた形の数(数: usize) -> Option<Self> {
        u32::try_from(数).ok().map(Self)
    }

    /// @explain @purpose 番号の値。描く側が描画束の番号を足し算で決めるときだけ読む。
    pub fn 値(self) -> u32 {
        self.0
    }
}
