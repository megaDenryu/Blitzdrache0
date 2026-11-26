//! 件の本体の塊の表の1組。新しい塊の識別子(8バイト)と、その塊のバイト列の長さ(u64)を、この順にリトルエンディアンで書いた16バイトである。
//! 並び順とバイト数は、書く側の `toバイト列` と読む側の `parseバイト列` の2つをこの型の中だけに持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」の「容れ物の形式」。

use blitz_design::{MValueObject, M不変Data};

use crate::塊の識別子;

// 塊の表の1組。新しい塊の識別子と、その塊のバイト列の長さ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 塊の表の組 {
    識別子: 塊の識別子,
    長さ: u64,
}

impl M不変Data for 塊の表の組 {}
impl MValueObject for 塊の表の組 {}

impl 塊の表の組 {
    // 1組のバイト数。
    pub(super) const バイト数: usize = 塊の識別子::バイト数 + 8;

    pub(super) const fn from識別子と長さ(識別子: 塊の識別子, 長さ: u64) -> Self {
        Self { 識別子, 長さ }
    }

    // 1組を書く16バイト。バイト列の並び順は `parseバイト列` が読む順と同じである。
    pub(super) fn toバイト列(self) -> [u8; Self::バイト数] {
        let mut バイト列 = [0u8; Self::バイト数];
        for (書き込み先, バイト) in バイト列.iter_mut().zip(self.識別子.toバイト列().iter().chain(&self.長さ.to_le_bytes())) {
            *書き込み先 = *バイト;
        }
        バイト列
    }

    // 読んだバイト列を、`toバイト列` が書いた順に読む。16バイトに足りなければ None を返す。
    pub(super) fn parseバイト列(バイト列: &[u8]) -> Option<Self> {
        let (識別子, 残り) = バイト列.split_first_chunk::<{ 塊の識別子::バイト数 }>()?;
        let (長さ, _) = 残り.split_first_chunk::<8>()?;
        Some(Self::from識別子と長さ(塊の識別子::fromバイト列(*識別子), u64::from_le_bytes(*長さ)))
    }

    // 新しい塊の識別子。
    pub(super) const fn 識別子(&self) -> 塊の識別子 {
        self.識別子
    }

    // 新しい塊のバイト列の長さ。
    pub(super) const fn 長さ(&self) -> u64 {
        self.長さ
    }
}
