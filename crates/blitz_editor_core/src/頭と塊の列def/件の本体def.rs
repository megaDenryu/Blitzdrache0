//! 件の本体を書くバイト列の並びと、本体の前に付ける件の頭(本体の長さと確かめの値)を組む工程。受け取るのは頭と塊の列であり、返すのは、塊と頭を写さずに借りたバイト列の並びと12バイトの件の頭である。
//! 本体の並びは、新しい塊の数(u32)・塊の表(識別子 u64 と長さ u64 の組)・塊のバイト列・目録(頭の長さ u64・頭・塊の数 u32・識別子 u64 の列)である。整数はリトルエンディアンである。
//! 確かめの値は、書く前にメモリの上の並びから計算する。書いた後に戻って書き直さない。末尾へ足す件(V2)も同じ計算で書くためである。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」の「容れ物の形式」。

use std::collections::HashSet;

use crate::{識別子の付いた塊, 頭と塊の列};

// 件の頭のバイト数。本体の長さ(u64)と確かめの値(u32)である。
pub(super) const 件の頭のバイト数: usize = 12;

// 件の本体のバイト列の並び。塊と頭は列から借りる。
pub(super) struct 件の本体<'列> {
    塊の表: Vec<u8>,                // 新しい塊の数と、識別子と長さの組の列
    新しい塊list: Vec<&'列 [u8]>,   // 塊の表の順の、新しい塊のバイト列
    頭の長さ: [u8; 8],
    頭: &'列 [u8],
    目録の識別子list: Vec<u8>,      // 目録の塊の数と、並びの順の識別子の列
}

impl<'列> 件の本体<'列> {
    // 列の中で最初に現れた識別子の塊を、新しい塊として書く本体。件を1つだけ持つ容れ物の本体であり、目録の指す塊を全部持つ。
    pub(super) fn from頭と塊の列(列: &'列 頭と塊の列) -> Self {
        let mut 現れた識別子 = HashSet::new();
        let 新しい塊: Vec<&'列 識別子の付いた塊> = 列.塊list().iter().filter(|塊| 現れた識別子.insert(塊.識別子())).collect();
        let mut 塊の表 = Vec::with_capacity(4 + 16 * 新しい塊.len());
        塊の表.extend_from_slice(&to数のバイト列(新しい塊.len()));
        for 塊 in &新しい塊 {
            塊の表.extend_from_slice(&塊.識別子().番号().to_le_bytes());
            塊の表.extend_from_slice(&to長さのバイト列(塊.バイト列().len()));
        }
        let mut 目録の識別子list = Vec::with_capacity(4 + 8 * 列.塊list().len());
        目録の識別子list.extend_from_slice(&to数のバイト列(列.塊list().len()));
        for 塊 in 列.塊list() {
            目録の識別子list.extend_from_slice(&塊.識別子().番号().to_le_bytes());
        }
        Self {
            塊の表,
            新しい塊list: 新しい塊.iter().map(|塊| 塊.バイト列()).collect(),
            頭の長さ: to長さのバイト列(列.頭().len()),
            頭: 列.頭(),
            目録の識別子list,
        }
    }

    // 本体を書く順のバイト列。
    pub(super) fn iterバイト列(&self) -> impl Iterator<Item = &[u8]> {
        std::iter::once(self.塊の表.as_slice())
            .chain(self.新しい塊list.iter().map(|バイト列| &バイト列[..]))
            .chain([self.頭の長さ.as_slice(), self.頭, self.目録の識別子list.as_slice()])
    }

    // 本体の前に付ける件の頭。本体の全部の長さと、本体の全部の CRC-32 である。
    pub(super) fn to件の頭(&self) -> [u8; 件の頭のバイト数] {
        let mut 確かめの値の計算 = crc32fast::Hasher::new();
        let mut 長さ = 0usize;
        for バイト列 in self.iterバイト列() {
            確かめの値の計算.update(バイト列);
            長さ += バイト列.len();
        }
        let mut 件の頭 = [0u8; 件の頭のバイト数];
        件の頭[..8].copy_from_slice(&to長さのバイト列(長さ));
        件の頭[8..].copy_from_slice(&確かめの値の計算.finalize().to_le_bytes());
        件の頭
    }
}

// 塊の数を u32 で書くバイト列。
fn to数のバイト列(数: usize) -> [u8; 4] {
    match u32::try_from(数) {
        Ok(数) => 数.to_le_bytes(),
        Err(_) => panic!("1つの件の塊の数が u32 の上限を超えた。種類が持てる塊の数(モデルは画像16枚の区画と形の塊)はこれよりずっと少ないので、種類の頭と塊の列の組み方に誤りがある"),
    }
}

// バイト数を u64 で書くバイト列。usize は u64 に収まるので、収まらないときは起きない。
fn to長さのバイト列(長さ: usize) -> [u8; 8] {
    u64::try_from(長さ).unwrap_or(u64::MAX).to_le_bytes()
}
