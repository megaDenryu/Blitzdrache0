//! 識別子のハッシュ器: 要素の識別子を鍵にする表で、識別子が作るときに計算して持つハッシュの値を、もう一度 SipHash にかけずに使うハッシュ器。

use std::hash::{BuildHasher, Hasher};

// 書き込んだ値を混ぜる奇数の掛け数。掛け算は奇数なら1対1なので、異なる値が同じ値にならない。
const 混ぜる掛け数: u64 = 0x9E37_79B9_7F4A_7C15;

/// 識別子のハッシュ器とは、要素の識別子(頂点・面の識別子と、その組である辺の両端など)を鍵にする表に渡す、ハッシュの値の作り方のことである。
/// 識別子のハッシュは、由来を作るときに1度だけ SipHash で計算して持った値を書き出すだけなので、表の既定の SipHash でもう一度かけると、同じ混ぜ方を2回払うことになる。この型は書き込まれた値を掛け算1回で混ぜるだけにする。
/// 注意: 鍵の値を利用者が自由に選べる表(ファイルから読んだ文字列など)には使わない。混ぜ方が弱く、わざと衝突させた鍵で表が遅くなりうるためである。識別子のハッシュの値は SipHash の出力なので偏らない。
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct 識別子のハッシュ器 {
    状態: u64,
}

impl BuildHasher for 識別子のハッシュ器 {
    type Hasher = Self;

    fn build_hasher(&self) -> Self {
        Self::default()
    }
}

impl Hasher for 識別子のハッシュ器 {
    fn write_u64(&mut self, 値: u64) {
        self.状態 = (self.状態.rotate_left(26) ^ 値).wrapping_mul(混ぜる掛け数);
    }

    // 識別子のほかの値(列挙の選択肢の番号など)は、8バイトずつ u64 として混ぜる。
    fn write(&mut self, バイト列: &[u8]) {
        for 塊 in バイト列.chunks(8) {
            let mut 詰めた塊 = [0_u8; 8];
            詰めた塊[..塊.len()].copy_from_slice(塊);
            self.write_u64(u64::from_le_bytes(詰めた塊));
        }
    }

    fn finish(&self) -> u64 {
        self.状態
    }
}
