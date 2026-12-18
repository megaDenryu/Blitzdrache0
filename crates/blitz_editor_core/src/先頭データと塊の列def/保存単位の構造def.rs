//! @explain 保存単位のヘッダーを読み、保存単位の本体の範囲と各塊の位置を調べる型。塊の表の後ろにある塊と目録の中身は、長さを使って飛ばす。

use std::collections::HashMap;

use blitz_design::{MValueObject, M不変Data};

use super::バイト数をu64へ変換する;
use super::ファイル内の範囲def::ファイル内の範囲;
use super::保存単位のread_error::保存単位のreadError;
use super::保存単位のヘッダーdef::保存単位のヘッダー;
use super::保存単位の範囲とヘッダーdef::保存単位の範囲とヘッダー;
use super::塊の表の組def::塊の表の組;
use super::容れ物の読み込み元def::容れ物の読み込み元;
use crate::塊の識別子;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 保存単位の構造 {
    ヘッダー: 保存単位のヘッダー,
    保存単位の範囲: ファイル内の範囲, // 保存単位のヘッダーの先頭から本体の終わりまで
    本体の範囲: ファイル内の範囲,
    先頭データの範囲: ファイル内の範囲,
    目録の範囲: ファイル内の範囲, // 目録の塊の識別子を並べた部分。塊の数は含まない
    新しい塊の数: u32,
}

impl M不変Data for 保存単位の構造 {}
impl MValueObject for 保存単位の構造 {}

// @explain 1保存単位の構造を読み終えた時点で、保存単位と塊の範囲を登録する側へ渡す。
pub(super) struct 保存単位の構造と塊の範囲 {
    pub(super) 構造: 保存単位の構造,
    pub(super) 塊の範囲map: HashMap<塊の識別子, ファイル内の範囲>,
}

impl 保存単位の構造 {
    pub(super) fn try_read<読み込み元の型: 容れ物の読み込み元>(
        読み込み元: &mut 読み込み元の型, 先頭: u64
    ) -> Result<保存単位の構造と塊の範囲, 保存単位のreadError<読み込み元の型::入出力Error>> {
        let 保存単位のヘッダーと新しい塊の数のバイト列 = 読み込み元.try_read固定長のバイト列::<{ 保存単位のヘッダー::バイト数 + 4 }>(先頭)?;
        let (ヘッダーのバイト列, 残り) = 保存単位のヘッダーと新しい塊の数のバイト列.split_first_chunk::<{ 保存単位のヘッダー::バイト数 }>().ok_or(保存単位のreadError::内容破損)?;
        let ヘッダー = 保存単位のヘッダー::parseバイト列(ヘッダーのバイト列).ok_or(保存単位のreadError::内容破損)?;
        let ファイル内の範囲 = 読み込み元.全体の範囲();
        let 本体の先頭 = ファイル内の範囲.calc範囲内の終了位置(先頭, バイト数をu64へ変換する(保存単位のヘッダー::バイト数)).ok_or(保存単位のreadError::内容破損)?;
        let 本体の範囲 = ファイル内の範囲.部分範囲を切り出す(本体の先頭, ヘッダー.本体の長さ()).ok_or(保存単位のreadError::内容破損)?;
        let 保存単位の範囲 = ファイル内の範囲::from先頭と終わり(先頭, 本体の範囲.終わり()).ok_or(保存単位のreadError::内容破損)?;
        let 新しい塊の数 = 残り.first_chunk::<4>().copied().map(u32::from_le_bytes).ok_or(保存単位のreadError::内容破損)?;
        let 表の先頭 = 本体の範囲.calc範囲内の終了位置(本体の先頭, 4).ok_or(保存単位のreadError::内容破損)?;
        let 表の長さ = u64::from(新しい塊の数) * バイト数をu64へ変換する(塊の表の組::バイト数);
        let 表の範囲 = 本体の範囲.部分範囲を切り出す(表の先頭, 表の長さ).ok_or(保存単位のreadError::内容破損)?;
        let 塊の表のバイト列 = 読み込み元.try_read指定範囲(表の範囲)?;
        let mut 位置 = 表の範囲.終わり();
        let mut 塊の範囲map = HashMap::new();
        let 塊の表の組iter = 塊の表のバイト列.chunks_exact(塊の表の組::バイト数);
        塊の範囲map.try_reserve(塊の表の組iter.len())?;
        for 組 in 塊の表の組iter {
            let 組 = 塊の表の組::parseバイト列(組).ok_or(保存単位のreadError::内容破損)?;
            let 範囲 = 本体の範囲.部分範囲を切り出す(位置, 組.長さ()).ok_or(保存単位のreadError::内容破損)?;
            if 塊の範囲map.insert(組.識別子(), 範囲).is_some() {
                return Err(保存単位のreadError::内容破損);
            }
            位置 = 範囲.終わり();
        }

        let 先頭データの開始位置 = 本体の範囲.calc範囲内の終了位置(位置, 8).ok_or(保存単位のreadError::内容破損)?;
        let 先頭データの長さ = u64::from_le_bytes(読み込み元.try_read固定長のバイト列(位置)?);
        let 先頭データの終了位置 = 本体の範囲.calc範囲内の終了位置(先頭データの開始位置, 先頭データの長さ).ok_or(保存単位のreadError::内容破損)?;
        let 目録の識別子listの先頭 = 本体の範囲.calc範囲内の終了位置(先頭データの終了位置, 4).ok_or(保存単位のreadError::内容破損)?;
        let 目録の塊の数 = u32::from_le_bytes(読み込み元.try_read固定長のバイト列(先頭データの終了位置)?);
        if 本体の範囲.終わり() - 目録の識別子listの先頭 != u64::from(目録の塊の数) * バイト数をu64へ変換する(塊の識別子::バイト数) {
            return Err(保存単位のreadError::内容破損);
        }
        Ok(保存単位の構造と塊の範囲 {
            構造: Self {
                ヘッダー,
                保存単位の範囲,
                本体の範囲,
                先頭データの範囲: ファイル内の範囲::from先頭と終わり(先頭データの開始位置, 先頭データの終了位置).ok_or(保存単位のreadError::内容破損)?,
                目録の範囲: ファイル内の範囲::from先頭と終わり(目録の識別子listの先頭, 本体の範囲.終わり()).ok_or(保存単位のreadError::内容破損)?,
                新しい塊の数,
            },
            塊の範囲map,
        })
    }

    pub(super) fn ヘッダー(&self) -> 保存単位のヘッダー {
        self.ヘッダー
    }

    // @purpose この保存単位の範囲とヘッダー。この保存単位がファイルの最後に採った保存単位なら、足す前の確認のために、容れ物の書き込み済み情報が保持する。
    pub(super) fn to保存単位の範囲とヘッダー(&self) -> 保存単位の範囲とヘッダー {
        保存単位の範囲とヘッダー::from範囲とヘッダー(self.保存単位の範囲, self.ヘッダー)
    }

    pub(super) fn 本体の範囲(&self) -> ファイル内の範囲 {
        self.本体の範囲
    }

    // @explain 先頭データのバイト列の範囲。先頭データの長さを書いた8バイトは含まない。
    pub(super) fn 先頭データの範囲(&self) -> ファイル内の範囲 {
        self.先頭データの範囲
    }

    // @explain 目録の塊の識別子を並べたバイト列の範囲。
    pub(super) fn 目録の範囲(&self) -> ファイル内の範囲 {
        self.目録の範囲
    }

    pub(super) fn 新しい塊の数(&self) -> u32 {
        self.新しい塊の数
    }
}
