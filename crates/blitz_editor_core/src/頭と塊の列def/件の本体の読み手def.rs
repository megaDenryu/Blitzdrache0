//! 候補の本体を塊ごとに確保して読み、読み切った本体の CRC-32 が件の頭の値と合うときに中身を返す。塊の表は、先に確認した識別子・位置・長さと照合する。

use std::collections::{HashMap, hash_map::Entry};
use std::ops::Range;

use super::to長さのu64;
use super::件の構造def::{try_終わり, 件の構造, 塊の位置Map};
use super::塊の表の組def::塊の表の組;
use super::容れ物の読み元def::{件の読みの中断, 容れ物の読み元};
use super::採った件の中身def::読んだ件;
use crate::{塊の識別子, 識別子の付いた塊};

pub(super) struct 件の本体の読み手<'読み元, 元: 容れ物の読み元> {
    読み元: &'読み元 mut 元,
    残り: Range<u64>,
    確かめの値の計算器: crc32fast::Hasher,
}

impl<元: 容れ物の読み元> 件の本体の読み手<'_, 元> {
    pub(super) fn try_read件の本体(読み元: &mut 元, 件: &件の構造, 塊の位置map: &塊の位置Map) -> Result<読んだ件, 件の読みの中断<元::入出力Error>> {
        let mut 読み手 = 件の本体の読み手 {
            読み元,
            残り: 件.本体(),
            確かめの値の計算器: crc32fast::Hasher::new(),
        };
        let 新しい塊の数 = u32::from_le_bytes(読み手.try_配列を読む()?);
        if 新しい塊の数 != 件.新しい塊の数() {
            return Err(件の読みの中断::採らない);
        }
        let 新しい塊map = 読み手.try_read新しい塊(新しい塊の数, 塊の位置map)?;
        let 頭の長さ = u64::from_le_bytes(読み手.try_配列を読む()?);
        let 頭 = 読み手.try_バイト列を読む(頭の長さ)?;
        let 目録の塊の数 = u32::from_le_bytes(読み手.try_配列を読む()?);
        let 目録のバイト数 = u64::from(目録の塊の数) * to長さのu64(塊の識別子::バイト数);
        if 読み手.残り.end - 読み手.残り.start != 目録のバイト数 {
            return Err(件の読みの中断::採らない);
        }
        let 目録 = 読み手.try_バイト列を読む(目録のバイト数)?;
        if !件.頭().確かめの値が合うか(読み手.確かめの値の計算器.finalize()) {
            return Err(件の読みの中断::採らない);
        }
        let 目録の識別子list = 目録.as_chunks::<{ 塊の識別子::バイト数 }>().0.iter().copied().map(塊の識別子::fromバイト列).collect();
        Ok(読んだ件::from本体(新しい塊map, 頭, 目録の識別子list))
    }

    fn try_read新しい塊(&mut self, 新しい塊の数: u32, 塊の位置map: &塊の位置Map) -> Result<HashMap<塊の識別子, 識別子の付いた塊>, 件の読みの中断<元::入出力Error>> {
        let 塊の表 = self.try_バイト列を読む(u64::from(新しい塊の数) * to長さのu64(塊の表の組::バイト数))?;
        let mut 新しい塊map = HashMap::new();
        for 組 in 塊の表.chunks_exact(塊の表の組::バイト数) {
            let 組 = 塊の表の組::parseバイト列(組).ok_or(件の読みの中断::採らない)?;
            let 終わり = try_終わり(self.残り.clone(), 組.長さ())?;
            let 範囲 = self.残り.start..終わり;
            if 塊の位置map.get(&組.識別子()) != Some(&範囲) {
                return Err(件の読みの中断::採らない);
            }
            let Entry::Vacant(新しい塊) = 新しい塊map.entry(組.識別子()) else {
                return Err(件の読みの中断::採らない);
            };
            let バイト列 = self.try_バイト列を読む(組.長さ())?;
            新しい塊.insert(識別子の付いた塊::from識別子とバイト列(組.識別子(), バイト列));
        }
        Ok(新しい塊map)
    }

    fn try_バイト列を読む(&mut self, 長さ: u64) -> Result<Vec<u8>, 件の読みの中断<元::入出力Error>> {
        let 終わり = try_終わり(self.残り.clone(), 長さ)?;
        let 読んだ = self.読み元.try_範囲を読む(self.残り.start..終わり)?;
        self.確かめの値の計算器.update(&読んだ);
        self.残り.start = 終わり;
        Ok(読んだ)
    }

    fn try_配列を読む<const バイト数: usize>(&mut self) -> Result<[u8; バイト数], 件の読みの中断<元::入出力Error>> {
        let 終わり = try_終わり(self.残り.clone(), to長さのu64(バイト数))?;
        let 読んだ = self.読み元.try_配列を読む(self.残り.start)?;
        self.確かめの値の計算器.update(&読んだ);
        self.残り.start = 終わり;
        Ok(読んだ)
    }
}
