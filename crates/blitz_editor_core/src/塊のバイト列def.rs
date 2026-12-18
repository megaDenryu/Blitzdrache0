//! @explain @purpose @see 塊の中身のバイト列。容れ物で書く種類が作った後に変えず、`Arc` で共有して、保存のたびにコピーせずに識別子の付いた塊へ渡す。
//! `Vec<u8>` を包むのは、`Arc` の中身を名前の付いた共有される不変データにするためと、作った `Vec<u8>` をコピーせずに `Arc` へ入れるためである(`Arc<[u8]>` へはコピーが要る)。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」「判断8」。

use blitz_design::M共有される不変Data;

/// @explain @contract 塊のバイト列とは、容れ物で書く種類が塊として書く、作った後に変えないバイト列のことである。モデルでは形の JSON か区画の PNG である。
#[derive(Debug, PartialEq, Eq)]
pub struct 塊のバイト列(Vec<u8>);

impl M共有される不変Data for 塊のバイト列 {}

impl 塊のバイト列 {
    /// @explain バイト列をコピーせずに包む。
    pub fn fromバイト列(バイト列: Vec<u8>) -> Self {
        Self(バイト列)
    }

    pub fn バイト列(&self) -> &[u8] {
        &self.0
    }
}
