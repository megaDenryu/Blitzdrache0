//! @explain @purpose UVの位置のハッシュ器: 平面図の重なりの除去で、UV の位置と線分を鍵にする集合に渡すハッシュの値の作り方。既定の SipHash の代わりに、書き込んだ値を掛け算で混ぜるだけにする。
//! 鍵は、利用者がファイルから選ぶ文字列などではなく、メッシュの UV から作る位置なので、わざと衝突させた鍵で集合が遅くなる心配は要らない。ドラッグのあいだ、描画1回ごとに面の角の数の2倍ほど集合へ入れるので、1回の計算コストを下げる。

use std::hash::{BuildHasher, Hasher};

// @proof 書き込んだ値を混ぜる奇数の乗数。掛け算は奇数なら1対1なので、異なる値が同じ値にならない。
const 混ぜる乗数: u64 = 0x9E37_79B9_7F4A_7C15;

// @proof @explain @purpose UVの位置のハッシュ器とは、UV の位置(とその2つを結ぶ線分)を鍵にする集合に渡す、ハッシュの値の作り方のことである。
// UV の成分の2進表現は、0.5 や 0.25 のような区切りのよい値で下位のビットが零になる。集合は下位のビットで入れ場所を決めるので、返す前に上位のビットを下位へ混ぜる。
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct UVの位置のハッシュ器 {
    状態: u64,
}

impl BuildHasher for UVの位置のハッシュ器 {
    type Hasher = Self;

    fn build_hasher(&self) -> Self {
        Self::default()
    }
}

impl Hasher for UVの位置のハッシュ器 {
    // @explain UV の位置は、成分ごとに2進表現の u32 を書き込む。
    fn write_u32(&mut self, 値: u32) {
        self.write_u64(u64::from(値));
    }

    fn write_u64(&mut self, 値: u64) {
        self.状態 = (self.状態.rotate_left(26) ^ 値).wrapping_mul(混ぜる乗数);
    }

    // @explain ほかの値は、8バイトずつ u64 として混ぜる。
    fn write(&mut self, バイト列: &[u8]) {
        for 塊 in バイト列.chunks(8) {
            let mut 詰めた塊 = [0_u8; 8];
            詰めた塊[..塊.len()].copy_from_slice(塊);
            self.write_u64(u64::from_le_bytes(詰めた塊));
        }
    }

    fn finish(&self) -> u64 {
        self.状態 ^ (self.状態 >> 32)
    }
}
