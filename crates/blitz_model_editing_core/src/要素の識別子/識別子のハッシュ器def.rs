//! 識別子のハッシュ器: 要素の識別子を鍵にする表で、識別子が作るときに計算して持つハッシュの値を、もう一度 SipHash にかけずに使うハッシュ器。
//! 使える鍵は、メソッドを持たないトレイト `識別子の鍵` を実装した型だけに型で限る。識別子のほかの鍵の表では、表を作れても鍵を入れる口と探す口がコンパイルを通らない。

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::{BuildHasher, Hash, Hasher};
use std::marker::PhantomData;

use crate::{辺の両端, 面の識別子, 頂点の識別子};

// 書き込んだ値を混ぜる奇数の掛け数。掛け算は奇数なら1対1なので、異なる値が同じ値にならない。
const 混ぜる掛け数: u64 = 0x9E37_79B9_7F4A_7C15;

/// 識別子の鍵とは、識別子のハッシュ器を使う表の鍵にしてよい型が実装する、メソッドを持たないトレイトのことである。ハッシュへ書く値が、要素の識別子が作るときに SipHash で計算して持った値だけである型が、これを実装する。
/// 鍵の値を利用者が自由に選べる型(ファイルから読んだ文字列など)には実装しない。混ぜ方が弱く、わざと衝突させた鍵で表が遅くなりうるためである。
pub(crate) trait 識別子の鍵: Hash + Eq {}

impl 識別子の鍵 for 頂点の識別子 {}
impl 識別子の鍵 for 面の識別子 {}
impl 識別子の鍵 for 辺の両端 {}
impl<鍵: 識別子の鍵> 識別子の鍵 for &鍵 {}

/// 識別子を鍵にするMap とは、識別子の鍵から値を探す表のことである。
pub(crate) type 識別子を鍵にするMap<鍵, 値> = HashMap<鍵, 値, 識別子のハッシュ器<鍵>>;

/// 識別子のSet とは、識別子の鍵の重なりの無い集まりのことである。
pub(crate) type 識別子のSet<鍵> = HashSet<鍵, 識別子のハッシュ器<鍵>>;

/// 識別子のハッシュ器とは、識別子の鍵を鍵にする表に渡す、ハッシュの値の作り方のことである。型引数は表の鍵の型であり、`識別子の鍵` を実装した鍵でだけハッシュ器として働く。
/// 識別子のハッシュは、由来を作るときに1度だけ SipHash で計算して持った値を書き出すだけなので、表の既定の SipHash でもう一度かけると、同じ混ぜ方を2回払うことになる。この型は書き込まれた値を掛け算1回で混ぜるだけにする。
pub(crate) struct 識別子のハッシュ器<鍵> {
    状態: u64,
    鍵の型: PhantomData<fn() -> 鍵>, // 鍵の型だけを持つ。`fn() -> 鍵` にしたのは、鍵を所有せず、鍵の寿命について表の型を共変のまま保つためである
}

// derive で書くと、型引数の鍵にも Default・Clone・Copy が求められるので、鍵に依らない形で手で書く。
impl<鍵> Default for 識別子のハッシュ器<鍵> {
    fn default() -> Self {
        Self { 状態: 0, 鍵の型: PhantomData }
    }
}

impl<鍵> Clone for 識別子のハッシュ器<鍵> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<鍵> Copy for 識別子のハッシュ器<鍵> {}

impl<鍵> fmt::Debug for 識別子のハッシュ器<鍵> {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.debug_struct("識別子のハッシュ器").field("状態", &self.状態).finish()
    }
}

impl<鍵: 識別子の鍵> BuildHasher for 識別子のハッシュ器<鍵> {
    type Hasher = Self;

    fn build_hasher(&self) -> Self {
        Self::default()
    }
}

impl<鍵: 識別子の鍵> Hasher for 識別子のハッシュ器<鍵> {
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
