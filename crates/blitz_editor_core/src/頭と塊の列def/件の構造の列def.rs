//! 構造が成り立った件を記録し、後ろの件から候補にする。候補の本体と、候補より前の塊の位置は、同じ塊の位置の表で調べる。

use std::collections::HashMap;

use super::ファイル内の範囲def::ファイル内の範囲;
use super::件の構造def::件の構造;
use super::塊の位置def::塊の位置;
use super::容れ物の読み元def::{件の読み込みの中断, 容れ物の読み元};
use crate::塊の識別子;

#[derive(Default)]
pub(super) struct 件の構造の列 {
    件list: Vec<件の構造>,
    塊の範囲map: HashMap<塊の識別子, ファイル内の範囲>,
}

impl 件の構造の列 {
    pub(super) fn try_read次の件<読み元の型: 容れ物の読み元>(&mut self, 読み元: &mut 読み元の型, 先頭: u64) -> Result<u64, 件の読み込みの中断<読み元の型::入出力Error>> {
        let 件 = 件の構造::try_read(読み元, 先頭, &mut self.塊の範囲map)?;
        let 終わり = 件.本体の範囲().終わり();
        self.件list.try_reserve(1)?;
        self.件list.push(件);
        Ok(終わり)
    }

    pub(super) fn iter候補(&self) -> impl Iterator<Item = 件の候補<'_>> {
        self.件list.iter().rev().map(|構造| 件の候補 { 構造, 件list: self })
    }

    fn 塊の範囲(&self, 識別子: 塊の識別子) -> Option<ファイル内の範囲> {
        self.塊の範囲map.get(&識別子).copied()
    }

    fn iter終わりまでの識別子(&self, 終わり: u64) -> impl Iterator<Item = 塊の識別子> {
        self.塊の範囲map.iter().filter_map(move |(識別子, 範囲)| (範囲.先頭() < 終わり).then_some(*識別子))
    }
}

pub(super) struct 件の候補<'件list> {
    構造: &'件list 件の構造,
    件list: &'件list 件の構造の列,
}

impl 件の候補<'_> {
    pub(super) fn 構造(&self) -> &件の構造 {
        self.構造
    }

    pub(super) fn 塊の範囲(&self, 識別子: 塊の識別子) -> Option<ファイル内の範囲> {
        self.件list.塊の範囲(識別子)
    }

    pub(super) fn 前の件の塊の位置(&self, 識別子: 塊の識別子) -> Option<塊の位置> {
        let 範囲 = self.塊の範囲(識別子)?;
        (範囲.終わり() <= self.構造.本体の範囲().先頭()).then_some(塊の位置::from識別子と範囲(識別子, 範囲))
    }

    pub(super) fn iter候補までの識別子(&self) -> impl Iterator<Item = 塊の識別子> {
        self.件list.iter終わりまでの識別子(self.構造.本体の範囲().終わり())
    }
}
