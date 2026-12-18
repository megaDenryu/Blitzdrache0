//! @explain @see 名前を付けて保存してよいかの確認Error: 開いているファイルに名前を付けて保存してはいけない理由。
//! 参照: `_doc/設計/骨格のファイルの実装の設計.md` の判断A7。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 名前を付けて保存してよいかの確認Errorとは、開いているファイルに名前を付けて保存してはいけない理由のことである。この失敗を返したときは、保存先を選ばせず、何も変えていない。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum 名前を付けて保存してよいかの確認Error {
    #[error("骨格のファイルに名前を付けて保存すると、同じ骨格のファイルを2つの名前で持つことになる(同じアセットの識別子を持つ2つ目の骨格のファイルができる)ため、断った")]
    骨格のファイル, // 同じアセットの識別子を持つ2つ目のファイルを作らないため
}

impl M不変Data for 名前を付けて保存してよいかの確認Error {}
impl MValueObject for 名前を付けて保存してよいかの確認Error {}
