//! 保存単位の本体の前に付ける12バイトの保存単位の頭。本体の長さ(u64)と確かめの値(u32。本体の全部の CRC-32)を、この順にリトルエンディアンで並べたバイト列で持つ。
//! 保存単位の頭は、ファイルへ書くバイト列のとおりに持つ。書く側は `asバイト列` で借りて書き、読む側は `parseバイト列` か `fromバイト列` で作り、保存単位の頭どうしを `==` で比べる。読み手は保存単位の構造を読むときに本体の長さを使い、候補の本体を読むときに CRC-32 を確かめる。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」の「容れ物の形式」。

use blitz_design::{MValueObject, M不変Data};

// 保存単位の頭。保存単位の本体の長さと、保存単位の本体の全部の確かめの値の組を、ファイルへ書く順のバイト列で持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 保存単位の頭 {
    バイト列: [u8; 保存単位の頭::バイト数],
}

impl M不変Data for 保存単位の頭 {}
impl MValueObject for 保存単位の頭 {}

impl 保存単位の頭 {
    // 保存単位の頭のバイト数。
    pub(super) const バイト数: usize = 12;

    pub(super) fn from本体の長さと確かめの値(本体の長さ: u64, 確かめの値: u32) -> Self {
        let mut バイト列 = [0u8; Self::バイト数];
        for (書き込み先, バイト) in バイト列.iter_mut().zip(本体の長さ.to_le_bytes().iter().chain(&確かめの値.to_le_bytes())) {
            *書き込み先 = *バイト;
        }
        Self::fromバイト列(バイト列)
    }

    // ファイルへ書く順に並んだ、保存単位の頭のバイト列から作る。
    pub(super) const fn fromバイト列(バイト列: [u8; Self::バイト数]) -> Self {
        Self { バイト列 }
    }

    // 読んだバイト列の先頭から保存単位の頭を作る。保存単位の頭のバイト数に足りなければ None を返す。
    pub(super) fn parseバイト列(バイト列: &[u8]) -> Option<Self> {
        バイト列.first_chunk::<{ Self::バイト数 }>().copied().map(Self::fromバイト列)
    }

    // ファイルへ書く順のバイト列。
    pub(super) const fn asバイト列(&self) -> &[u8; Self::バイト数] {
        &self.バイト列
    }

    // 保存単位の本体の長さ。
    pub(super) const fn 本体の長さ(&self) -> u64 {
        let [長さ0, 長さ1, 長さ2, 長さ3, 長さ4, 長さ5, 長さ6, 長さ7, _, _, _, _] = self.バイト列;
        u64::from_le_bytes([長さ0, 長さ1, 長さ2, 長さ3, 長さ4, 長さ5, 長さ6, 長さ7])
    }

    // 読んだ本体から計算した確かめの値が、この保存単位の頭の値と等しいか。
    pub(super) const fn 確かめの値が合うか(&self, 計算した値: u32) -> bool {
        let [_, _, _, _, _, _, _, _, 値0, 値1, 値2, 値3] = self.バイト列;
        u32::from_le_bytes([値0, 値1, 値2, 値3]) == 計算した値
    }
}
