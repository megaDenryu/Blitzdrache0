//! 件の本体の前に付ける12バイトの件の頭。本体の長さ(u64)と確かめの値(u32。本体の全部の CRC-32)を、この順にリトルエンディアンで書く。
//! 書く側の `toバイト列` と読む側の `parseバイト列` の2つをこの型の中だけに置き、バイト列の並び順を1か所に揃える。書く側は本体を書く前にメモリ上のデータから作り、読む側は件の本体の読み手へこの値のまま渡す。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」の「容れ物の形式」。

use blitz_design::{MValueObject, M不変Data};

// 件の頭。件の本体の長さと、件の本体の全部の確かめの値の組。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 件の頭 {
    本体の長さ: u64,
    確かめの値: u32,
}

impl M不変Data for 件の頭 {}
impl MValueObject for 件の頭 {}

impl 件の頭 {
    // 件の頭のバイト数。
    pub(super) const バイト数: usize = 12;

    pub(super) const fn from本体の長さと確かめの値(本体の長さ: u64, 確かめの値: u32) -> Self {
        Self { 本体の長さ, 確かめの値 }
    }

    // 件の頭を書く12バイト。バイト列の並び順は `parseバイト列` が読む順と同じである。
    pub(super) fn toバイト列(self) -> [u8; Self::バイト数] {
        let mut バイト列 = [0u8; Self::バイト数];
        for (書き込み先, バイト) in バイト列.iter_mut().zip(self.本体の長さ.to_le_bytes().iter().chain(&self.確かめの値.to_le_bytes())) {
            *書き込み先 = *バイト;
        }
        バイト列
    }

    // 読んだバイト列を、`toバイト列` が書いた順に読む。12バイトに足りなければ None を返す。
    pub(super) fn parseバイト列(バイト列: &[u8]) -> Option<Self> {
        let (本体の長さ, 残り) = バイト列.split_first_chunk::<8>()?;
        let (確かめの値, _) = 残り.split_first_chunk::<4>()?;
        Some(Self::from本体の長さと確かめの値(u64::from_le_bytes(*本体の長さ), u32::from_le_bytes(*確かめの値)))
    }

    // 件の本体の長さ。
    pub(super) const fn 本体の長さ(&self) -> u64 {
        self.本体の長さ
    }

    // 読んだ本体から計算した確かめの値が、この件の頭の値と等しいか。
    pub(super) const fn 確かめの値が合うか(&self, 計算した値: u32) -> bool {
        self.確かめの値 == 計算した値
    }
}
