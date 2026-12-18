//! @explain @see 容れ物で書く種類が識別子を付けたバイト列。複製は中身をコピーせず、共有する塊のバイト列の `Arc` を1つ増やすだけである。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use crate::{塊のバイト列, 塊の識別子};

/// @proof @contract 識別子の付いた塊とは、容れ物で書く種類が、塊のバイト列に塊の識別子を付けた組のことである。同じ識別子の塊は中身も同じであることを、識別子を発行した種類が守る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 識別子の付いた塊 {
    識別子: 塊の識別子,
    バイト列: Arc<塊のバイト列>,
}

impl M不変Data for 識別子の付いた塊 {}
impl MValueObject for 識別子の付いた塊 {}

impl 識別子の付いた塊 {
    /// @explain 識別子と、まだ共有していないバイト列から作る。バイト列はコピーせずに `Arc` へ入れる。
    pub fn from識別子とバイト列(識別子: 塊の識別子, バイト列: Vec<u8>) -> Self {
        Self::from識別子と共有するバイト列(識別子, Arc::new(塊のバイト列::fromバイト列(バイト列)))
    }

    /// @explain 識別子と、種類が持ち続けている共有するバイト列から作る。保存のたびに `Arc` を1つ増やすだけで、中身をコピーしない。
    pub fn from識別子と共有するバイト列(識別子: 塊の識別子, バイト列: Arc<塊のバイト列>) -> Self {
        Self { 識別子, バイト列 }
    }

    pub fn 識別子(&self) -> 塊の識別子 {
        self.識別子
    }

    pub fn バイト列(&self) -> &[u8] {
        self.バイト列.バイト列()
    }

    /// @purpose 共有している中身。種類が持ち続けて、次の保存で同じ中身の塊をコピーせずに作るときに使う。
    pub fn 共有するバイト列(&self) -> &Arc<塊のバイト列> {
        &self.バイト列
    }
}
