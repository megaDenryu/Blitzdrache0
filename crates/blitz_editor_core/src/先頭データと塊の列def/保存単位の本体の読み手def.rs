//! @explain 候補の本体の範囲だけを先読みし、識別子ごとの塊として読み込む。塊の表を先に確認した位置と照合し、本体の CRC-32 が保存単位のヘッダーの値と一致するときに中身を返す。

use std::collections::{HashMap, hash_map::Entry};

use super::バイト数をu64へ変換する;
use super::保存単位のread_error::保存単位のreadError;
use super::保存単位の構造の列def::保存単位の候補;
use super::塊の表の組def::塊の表の組;
use super::容れ物の読み込み元def::容れ物の読み込み元;
use super::範囲の読み手def::範囲の読み手;
use super::読んだ保存単位def::読んだ保存単位;
use crate::{塊の識別子, 識別子の付いた塊};

const 読み込みバッファの最大バイト数: usize = 1024 * 1024;

pub(super) struct 保存単位の本体の読み手<'読み込み元, 読み込み元の型: 容れ物の読み込み元> {
    範囲の読み手: 範囲の読み手<'読み込み元, 読み込み元の型>,
    照合値の計算器: crc32fast::Hasher,
}

impl<読み込み元の型: 容れ物の読み込み元> 保存単位の本体の読み手<'_, 読み込み元の型> {
    pub(super) fn try_read保存単位の本体(読み込み元: &mut 読み込み元の型, 候補: &保存単位の候補<'_>) -> Result<読んだ保存単位, 保存単位のreadError<読み込み元の型::入出力Error>> {
        let 保存単位 = 候補.構造();
        let 範囲 = 保存単位.本体の範囲();
        let mut バッファ = Vec::new();
        let mut 読み手 = 保存単位の本体の読み手 {
            範囲の読み手: 範囲の読み手::from読み込み元と範囲とバッファ(読み込み元, 範囲, &mut バッファ, 読み込みバッファの最大バイト数),
            照合値の計算器: crc32fast::Hasher::new(),
        };
        let 新しい塊の数 = u32::from_le_bytes(読み手.try_read固定長のバイト列()?);
        if 新しい塊の数 != 保存単位.新しい塊の数() {
            return Err(保存単位のreadError::内容破損);
        }
        let 新しい塊map = 読み手.try_read新しい塊map(新しい塊の数, 候補)?;
        let 先頭データの長さ = u64::from_le_bytes(読み手.try_read固定長のバイト列()?);
        let 先頭データ = 読み手.try_read指定した長さのバイト列(先頭データの長さ)?;
        let 目録の塊の数 = u32::from_le_bytes(読み手.try_read固定長のバイト列()?);
        let 目録のバイト数 = u64::from(目録の塊の数) * バイト数をu64へ変換する(塊の識別子::バイト数);
        if 範囲.終わり() - 読み手.範囲の読み手.次の位置() != 目録のバイト数 {
            return Err(保存単位のreadError::内容破損);
        }
        let 目録 = 読み手.try_read指定した長さのバイト列(目録のバイト数)?;
        if !保存単位.ヘッダー().照合値が合うか(読み手.照合値の計算器.finalize()) {
            return Err(保存単位のreadError::内容破損);
        }
        let 識別子のバイト列list = 目録.as_chunks::<{ 塊の識別子::バイト数 }>().0;
        let mut 目録の識別子list = Vec::new();
        目録の識別子list.try_reserve_exact(識別子のバイト列list.len())?;
        目録の識別子list.extend(識別子のバイト列list.iter().copied().map(塊の識別子::fromバイト列));
        Ok(読んだ保存単位::from本体(新しい塊map, 先頭データ, 目録の識別子list))
    }

    fn try_read新しい塊map(&mut self, 新しい塊の数: u32, 候補: &保存単位の候補<'_>) -> Result<HashMap<塊の識別子, 識別子の付いた塊>, 保存単位のreadError<読み込み元の型::入出力Error>> {
        let 塊の表のバイト列 = self.try_read指定した長さのバイト列(u64::from(新しい塊の数) * バイト数をu64へ変換する(塊の表の組::バイト数))?;
        let mut 新しい塊map = HashMap::new();
        let 塊の表の組iter = 塊の表のバイト列.chunks_exact(塊の表の組::バイト数);
        新しい塊map.try_reserve(塊の表の組iter.len())?;
        for 組 in 塊の表の組iter {
            let 組 = 塊の表の組::parseバイト列(組).ok_or(保存単位のreadError::内容破損)?;
            let 範囲 = 候補.塊の範囲(組.識別子()).ok_or(保存単位のreadError::内容破損)?;
            if 範囲.先頭() != self.範囲の読み手.次の位置() || 範囲.長さ() != 組.長さ() {
                return Err(保存単位のreadError::内容破損);
            }
            let Entry::Vacant(空き枠) = 新しい塊map.entry(組.識別子()) else {
                return Err(保存単位のreadError::内容破損);
            };
            let バイト列 = self.try_read指定した長さのバイト列(組.長さ())?;
            空き枠.insert(識別子の付いた塊::from識別子とバイト列(組.識別子(), バイト列));
        }
        Ok(新しい塊map)
    }

    fn try_read指定した長さのバイト列(&mut self, 長さ: u64) -> Result<Vec<u8>, 保存単位のreadError<読み込み元の型::入出力Error>> {
        let 読んだバイト列 = self.範囲の読み手.try_readバイト列(長さ)?;
        self.照合値の計算器.update(&読んだバイト列);
        Ok(読んだバイト列)
    }

    fn try_read固定長のバイト列<const バイト数: usize>(&mut self) -> Result<[u8; バイト数], 保存単位のreadError<読み込み元の型::入出力Error>> {
        let mut 読み取り先の配列 = [0; バイト数];
        self.範囲の読み手.try_read続きのバイト列(&mut 読み取り先の配列)?;
        self.照合値の計算器.update(&読み取り先の配列);
        Ok(読み取り先の配列)
    }
}
