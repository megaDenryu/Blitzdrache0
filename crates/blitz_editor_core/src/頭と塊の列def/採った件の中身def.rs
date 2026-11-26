//! CRC-32 が合った候補の本体と、先に読んだ塊の位置から、目録が指す頭と塊の列を組む。前の件から読むのは、候補の目録が指す塊である。

use std::collections::{HashMap, HashSet};

use super::件の構造def::{件の構造, 塊の位置Map};
use super::前の件の塊を読む工程::try_read前の件の塊;
use super::容れ物の読み元def::{件の読みの中断, 容れ物の読み元};
use crate::{塊の識別子, 容れ物に書いた塊, 識別子の付いた塊, 読んだ容れ物, 頭と塊の列};

// 候補の本体を読み切り、CRC-32 を確かめた値。
pub(super) struct 読んだ件 {
    新しい塊map: HashMap<塊の識別子, 識別子の付いた塊>,
    頭: Vec<u8>,
    目録の識別子list: Vec<塊の識別子>,
}

impl 読んだ件 {
    pub(super) fn from本体(新しい塊map: HashMap<塊の識別子, 識別子の付いた塊>, 頭: Vec<u8>, 目録の識別子list: Vec<塊の識別子>) -> Self {
        Self { 新しい塊map, 頭, 目録の識別子list }
    }

    pub(super) fn try_into読んだ容れ物<元: 容れ物の読み元>(
        self,
        読み元: &mut 元,
        件: &件の構造,
        塊の位置map: &塊の位置Map,
    ) -> Result<読んだ容れ物, 件の読みの中断<元::入出力Error>> {
        let Self { 新しい塊map, 頭, 目録の識別子list } = self;
        let 本体 = 件.本体();
        let mut 前の件の識別子set = HashSet::new();
        let mut 前の件の塊の位置list = Vec::new();
        for &識別子 in &目録の識別子list {
            if 新しい塊map.contains_key(&識別子) || !前の件の識別子set.insert(識別子) {
                continue;
            }
            let 範囲 = 塊の位置map.get(&識別子).filter(|範囲| 範囲.end <= 本体.start).ok_or(件の読みの中断::採らない)?;
            前の件の塊の位置list.push((識別子, 範囲));
        }

        let 前の件の塊map = try_read前の件の塊(読み元, 前の件の塊の位置list)?;
        let 塊list = 目録の識別子list
            .iter()
            .map(|識別子| 新しい塊map.get(識別子).or_else(|| 前の件の塊map.get(識別子)).cloned().ok_or(件の読みの中断::採らない))
            .collect::<Result<Vec<_>, _>>()?;
        let 全部の識別子 = 塊の位置map.iter().filter_map(|(識別子, 範囲)| (範囲.start < 本体.end).then_some(*識別子));
        let 容れ物に書いた塊 = 容れ物に書いた塊::from読んだ識別子と大きさ(全部の識別子, 本体.end);
        Ok(読んだ容れ物::from列と書いた塊(頭と塊の列::from頭と塊list(頭, 塊list), 容れ物に書いた塊))
    }
}
