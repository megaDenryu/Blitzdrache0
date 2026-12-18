//! @explain @see 参照先のたどり方Kind: インスタンスの展開で、映しているプレハブのいちばん外側のインスタンス1つの参照先を、どこまでたどったかの区分。
//! 参照: `_doc/設計/プレハブのインスタンスの実装の設計.md` の決め2・決め5の「止まる所」と契約4、衝突カード C1・C3。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::アセットの識別子;
use blitz_prefab_editing_core::出現の止まった理由Kind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 参照先のたどり方Kind {
    /// @explain 参照先の中を最後までたどった。中で描けなかったものは、止まった所の数が答える。
    最後までたどった,
    /// @explain 展開でたどるノードの数が上限に達し、このインスタンスの中で止めたか、このインスタンスの前に止めたので中をたどっていない。
    上限で止めた,
    /// @explain @coupled 参照先のプレハブが開いていない。理由の文は、読む側が層3のアセットの識別子の表から取得する。
    参照先が開いていない(アセットの識別子),
    /// @explain 参照先が映しているプレハブ自身であり、たどると閉路になるので止めた。
    閉路で止めた,
}

impl M不変Data for 参照先のたどり方Kind {}
impl MValueObject for 参照先のたどり方Kind {}

impl 参照先のたどり方Kind {
    /// @explain @coupled 出現の止まった理由を、画面のいちばん外側のインスタンスのたどり方へ写す。プレハブの側の展開とシーン構造の展開が同じ写し方を使う。
    pub(crate) fn from出現の止まった理由(理由: 出現の止まった理由Kind) -> Self {
        match 理由 {
            出現の止まった理由Kind::道の上にある参照先 => Self::閉路で止めた,
            出現の止まった理由Kind::表に無い参照先(参照先) => Self::参照先が開いていない(参照先),
            出現の止まった理由Kind::上限 => Self::上限で止めた,
        }
    }
}
