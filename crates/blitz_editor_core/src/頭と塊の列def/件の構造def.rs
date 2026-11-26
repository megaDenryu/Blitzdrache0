//! 件の頭と、件の本体と塊の位置を読む工程。塊の表の後ろにある塊と目録の中身は、長さを使って飛ばす。

use std::collections::HashMap;
use std::ops::Range;

use super::to長さのu64;
use super::件の頭def::件の頭;
use super::塊の表の組def::塊の表の組;
use super::容れ物の読み元def::{件の読みの中断, 容れ物の読み元};
use crate::塊の識別子;

pub(super) type 塊の位置Map = HashMap<塊の識別子, Range<u64>>;

pub(super) struct 件の構造 {
    頭: 件の頭,
    本体: Range<u64>,
    新しい塊の数: u32,
}

impl 件の構造 {
    pub(super) fn try_read<元: 容れ物の読み元>(読み元: &mut 元, 先頭: u64) -> Result<(Self, 塊の位置Map), 件の読みの中断<元::入出力Error>> {
        let 頭と塊の数 = 読み元.try_配列を読む::<{ 件の頭::バイト数 + 4 }>(先頭)?;
        let (頭のバイト列, 残り) = 頭と塊の数.split_first_chunk::<{ 件の頭::バイト数 }>().ok_or(件の読みの中断::採らない)?;
        let 頭 = 件の頭::parseバイト列(頭のバイト列).ok_or(件の読みの中断::採らない)?;
        let 本体の先頭 = 先頭.checked_add(to長さのu64(件の頭::バイト数)).ok_or(件の読みの中断::採らない)?;
        let 本体の終わり = try_終わり(本体の先頭..読み元.長さ(), 頭.本体の長さ())?;
        let 本体 = 本体の先頭..本体の終わり;
        let 新しい塊の数 = 残り.first_chunk::<4>().copied().map(u32::from_le_bytes).ok_or(件の読みの中断::採らない)?;
        let 表の先頭 = try_終わり(本体.clone(), 4)?;
        let 表の終わり = try_終わり(表の先頭..本体.end, u64::from(新しい塊の数) * to長さのu64(塊の表の組::バイト数))?;
        let 塊の表 = 読み元.try_範囲を読む(表の先頭..表の終わり)?;
        let mut 位置 = 表の終わり;
        let mut 塊の位置map = HashMap::new();
        for 組 in 塊の表.chunks_exact(塊の表の組::バイト数) {
            let 組 = 塊の表の組::parseバイト列(組).ok_or(件の読みの中断::採らない)?;
            let 終わり = try_終わり(位置..本体.end, 組.長さ())?;
            if 塊の位置map.insert(組.識別子(), 位置..終わり).is_some() {
                return Err(件の読みの中断::採らない);
            }
            位置 = 終わり;
        }

        let 頭の先頭 = try_終わり(位置..本体.end, 8)?;
        let 頭の長さ = u64::from_le_bytes(読み元.try_配列を読む(位置)?);
        let 頭の終わり = try_終わり(頭の先頭..本体.end, 頭の長さ)?;
        let 識別子の先頭 = try_終わり(頭の終わり..本体.end, 4)?;
        let 目録の塊の数 = u32::from_le_bytes(読み元.try_配列を読む(頭の終わり)?);
        if 本体.end - 識別子の先頭 != u64::from(目録の塊の数) * to長さのu64(塊の識別子::バイト数) {
            return Err(件の読みの中断::採らない);
        }
        Ok((Self { 頭, 本体, 新しい塊の数 }, 塊の位置map))
    }

    pub(super) fn 頭(&self) -> 件の頭 {
        self.頭
    }

    pub(super) fn 本体(&self) -> Range<u64> {
        self.本体.clone()
    }

    pub(super) fn 新しい塊の数(&self) -> u32 {
        self.新しい塊の数
    }
}

// 指定した長さが収まるときだけ終わりの位置を返す。
pub(super) fn try_終わり<入出力>(範囲: Range<u64>, 長さ: u64) -> Result<u64, 件の読みの中断<入出力>> {
    範囲.start.checked_add(長さ).filter(|終わり| *終わり <= 範囲.end).ok_or(件の読みの中断::採らない)
}
