//! 起動の振り分け: 起動の引数の先頭の語だけで、エディターを動かす起動か、feature試遊のときだけ使う読み込みの確認かを分ける。
//!
//! 読み込みの確認はウインドウもログのファイルも作らないため、ログの書き手とフックを登録する前に分ける。エディターを動かす起動は、登録の後で引数の残りを読む。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.3。

use blitz_design::{MValueObject, M不変Data};

/// 起動の振り分けとは、起動の引数の先頭の語が、エディターを動かす起動か、試遊の読み込みの確認かのどちらを選ぶかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 起動の振り分けKind {
    エディターを動かす,
    #[cfg(feature = "試遊")]
    試遊の読み込みを確認する,
}

impl M不変Data for 起動の振り分けKind {}
impl MValueObject for 起動の振り分けKind {}
