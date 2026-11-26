//! 件の頭と、件の本体と塊の位置を読む工程。塊の表の後ろにある塊と目録の中身は、長さを使って飛ばす。

use std::collections::HashMap;

use blitz_design::{MValueObject, M不変Data};

use super::バイト数をu64へ変換する;
use super::ファイル内の範囲def::ファイル内の範囲;
use super::件の頭def::件の頭;
use super::塊の表の組def::塊の表の組;
use super::容れ物の読み元def::{件の読み込みの中断, 容れ物の読み元};
use crate::塊の識別子;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 件の構造 {
    頭: 件の頭,
    本体の範囲: ファイル内の範囲,
    新しい塊の数: u32,
}

impl M不変Data for 件の構造 {}
impl MValueObject for 件の構造 {}

impl 件の構造 {
    pub(super) fn try_read<読み元の型: 容れ物の読み元>(
        読み元: &mut 読み元の型,
        先頭: u64,
        前の件の塊の範囲map: &mut HashMap<塊の識別子, ファイル内の範囲>,
    ) -> Result<Self, 件の読み込みの中断<読み元の型::入出力Error>> {
        let 件の頭と新しい塊の数のバイト列 = 読み元.try_read固定バイト列::<{ 件の頭::バイト数 + 4 }>(先頭)?;
        let (頭のバイト列, 残り) = 件の頭と新しい塊の数のバイト列.split_first_chunk::<{ 件の頭::バイト数 }>().ok_or(件の読み込みの中断::内容不備)?;
        let 頭 = 件の頭::parseバイト列(頭のバイト列).ok_or(件の読み込みの中断::内容不備)?;
        let ファイルの範囲 = ファイル内の範囲::fromファイルの長さ(読み元.長さ());
        let 本体の先頭 = ファイルの範囲.try_calc範囲内の終わり(先頭, バイト数をu64へ変換する(件の頭::バイト数)).ok_or(件の読み込みの中断::内容不備)?;
        let 本体の範囲 = ファイルの範囲.try_部分範囲(本体の先頭, 頭.本体の長さ()).ok_or(件の読み込みの中断::内容不備)?;
        let 新しい塊の数 = 残り.first_chunk::<4>().copied().map(u32::from_le_bytes).ok_or(件の読み込みの中断::内容不備)?;
        let 表の先頭 = 本体の範囲.try_calc範囲内の終わり(本体の先頭, 4).ok_or(件の読み込みの中断::内容不備)?;
        let 表の長さ = u64::from(新しい塊の数) * バイト数をu64へ変換する(塊の表の組::バイト数);
        let 表の範囲 = 本体の範囲.try_部分範囲(表の先頭, 表の長さ).ok_or(件の読み込みの中断::内容不備)?;
        let 塊の表のバイト列 = 読み元.try_read指定範囲(表の範囲)?;
        let mut 位置 = 表の範囲.終わり();
        let mut 塊の範囲map = HashMap::new();
        let 塊の表の組iter = 塊の表のバイト列.chunks_exact(塊の表の組::バイト数);
        塊の範囲map.try_reserve(塊の表の組iter.len())?;
        for 組 in 塊の表の組iter {
            let 組 = 塊の表の組::parseバイト列(組).ok_or(件の読み込みの中断::内容不備)?;
            let 範囲 = 本体の範囲.try_部分範囲(位置, 組.長さ()).ok_or(件の読み込みの中断::内容不備)?;
            if 塊の範囲map.insert(組.識別子(), 範囲).is_some() {
                return Err(件の読み込みの中断::内容不備);
            }
            位置 = 範囲.終わり();
        }

        let 列の頭の先頭 = 本体の範囲.try_calc範囲内の終わり(位置, 8).ok_or(件の読み込みの中断::内容不備)?;
        let 列の頭の長さ = u64::from_le_bytes(読み元.try_read固定バイト列(位置)?);
        let 列の頭の終わり = 本体の範囲.try_calc範囲内の終わり(列の頭の先頭, 列の頭の長さ).ok_or(件の読み込みの中断::内容不備)?;
        let 目録の識別子listの先頭 = 本体の範囲.try_calc範囲内の終わり(列の頭の終わり, 4).ok_or(件の読み込みの中断::内容不備)?;
        let 目録の塊の数 = u32::from_le_bytes(読み元.try_read固定バイト列(列の頭の終わり)?);
        if 本体の範囲.終わり() - 目録の識別子listの先頭 != u64::from(目録の塊の数) * バイト数をu64へ変換する(塊の識別子::バイト数) {
            return Err(件の読み込みの中断::内容不備);
        }
        if 塊の範囲map.keys().any(|識別子| 前の件の塊の範囲map.contains_key(識別子)) {
            return Err(件の読み込みの中断::内容不備);
        }
        前の件の塊の範囲map.try_reserve(塊の範囲map.len())?;
        前の件の塊の範囲map.extend(塊の範囲map);
        Ok(Self { 頭, 本体の範囲, 新しい塊の数 })
    }

    pub(super) fn 頭(&self) -> 件の頭 {
        self.頭
    }

    pub(super) fn 本体の範囲(&self) -> ファイル内の範囲 {
        self.本体の範囲
    }

    pub(super) fn 新しい塊の数(&self) -> u32 {
        self.新しい塊の数
    }
}
