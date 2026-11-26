//! 構造が成り立った件を保持し、末尾側から採用候補にする。候補の本体にある塊と、それより前にある塊の位置は、共通の表で調べる。

use std::collections::{HashMap, TryReserveError};
use std::time::SystemTime;

use super::ファイル内の範囲def::ファイル内の範囲;
use super::件のreaderrordef::件のreadError;
use super::件の構造def::{件の構造, 件の構造と塊の範囲};
use super::塊の位置def::塊の位置;
use super::容れ物の読み元def::容れ物の読み元;
use crate::{塊の識別子, 容れ物の書き込み済み情報};

#[derive(Default)]
pub(super) struct 件の構造の列 {
    件の構造list: Vec<件の構造>,
    塊の範囲map: HashMap<塊の識別子, ファイル内の範囲>,
}

impl 件の構造の列 {
    pub(super) fn try_read次の件<読み元の型: 容れ物の読み元>(&mut self, 読み元: &mut 読み元の型, 先頭: u64) -> Result<u64, 件のreadError<読み元の型::入出力Error>> {
        let 件の構造と塊の範囲 { 構造, 塊の範囲map } = 件の構造::try_read(読み元, 先頭)?;
        if 塊の範囲map.keys().any(|識別子| self.塊の範囲map.contains_key(識別子)) {
            return Err(件のreadError::内容破損);
        }
        let 終わり = 構造.本体の範囲().終わり();
        self.塊の範囲map.try_reserve(塊の範囲map.len())?;
        self.件の構造list.try_reserve(1)?;
        self.塊の範囲map.extend(塊の範囲map);
        self.件の構造list.push(構造);
        Ok(終わり)
    }

    pub(super) fn iter候補(&self) -> impl Iterator<Item = 件の候補<'_>> {
        self.件の構造list.iter().rev().map(|構造| 件の候補 { 構造, 件の構造の列: self })
    }

    fn 塊の範囲(&self, 識別子: 塊の識別子) -> Option<ファイル内の範囲> {
        self.塊の範囲map.get(&識別子).copied()
    }

    fn iter終わりまでの識別子(&self, 終わり: u64) -> impl Iterator<Item = 塊の識別子> {
        self.塊の範囲map.iter().filter_map(move |(識別子, 範囲)| (範囲.先頭() < 終わり).then_some(*識別子))
    }
}

pub(super) struct 件の候補<'件の構造の列> {
    構造: &'件の構造の列 件の構造,
    件の構造の列: &'件の構造の列 件の構造の列,
}

impl 件の候補<'_> {
    pub(super) fn 構造(&self) -> &件の構造 {
        self.構造
    }

    pub(super) fn 塊の範囲(&self, 識別子: 塊の識別子) -> Option<ファイル内の範囲> {
        self.件の構造の列.塊の範囲(識別子)
    }

    pub(super) fn 前の件の塊の位置(&self, 識別子: 塊の識別子) -> Option<塊の位置> {
        let 範囲 = self.塊の範囲(識別子)?;
        (範囲.終わり() <= self.構造.本体の範囲().先頭()).then_some(塊の位置::from識別子と範囲(識別子, 範囲))
    }

    // この件を最後に採った件とする、容れ物の書き込み済み情報。最終更新時刻は、読んだファイルの開いた口から取った値である。
    pub(super) fn try_to書き込み済み情報(&self, 最終更新時刻: Option<SystemTime>) -> Result<容れ物の書き込み済み情報, TryReserveError> {
        let 終わり = self.構造.本体の範囲().終わり();
        容れ物の書き込み済み情報::try_from読んだ識別子と最後の件(self.件の構造の列.iter終わりまでの識別子(終わり), self.構造.to範囲と頭(), 最終更新時刻)
    }
}
