//! CRC-32 が合った候補の本体と、先に読んだ塊の位置から、目録が指す頭と塊の列を組む。前の件から読むのは、候補の目録が指す塊である。

use std::collections::{HashMap, HashSet};

use super::件の構造の列def::件の候補;
use super::前の件の塊を読む工程::try_read前の件の塊;
use super::容れ物の読み元def::{件の読み込みの中断, 容れ物の読み元};
use crate::{塊の識別子, 容れ物に書いた塊, 容れ物の読み込み結果, 識別子の付いた塊, 頭と塊の列};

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

    pub(super) fn try_read容れ物の読み込み結果<読み元の型: 容れ物の読み元>(
        self,
        読み元: &mut 読み元の型,
        候補: &件の候補<'_>,
    ) -> Result<容れ物の読み込み結果, 件の読み込みの中断<読み元の型::入出力Error>> {
        let Self { 新しい塊map, 頭, 目録の識別子list } = self;
        let mut 前の件の識別子set = HashSet::new();
        let mut 前の件の塊の位置list = Vec::new();
        for &識別子 in &目録の識別子list {
            if 新しい塊map.contains_key(&識別子) || 前の件の識別子set.contains(&識別子) {
                continue;
            }
            let 位置 = 候補.前の件の塊の位置(識別子).ok_or(件の読み込みの中断::内容不備)?;
            前の件の識別子set.try_reserve(1)?;
            前の件の塊の位置list.try_reserve(1)?;
            前の件の識別子set.insert(識別子);
            前の件の塊の位置list.push(位置);
        }

        let 前の件の塊map = try_read前の件の塊(読み元, 前の件の塊の位置list)?;
        let mut 塊list = Vec::new();
        塊list.try_reserve_exact(目録の識別子list.len())?;
        for 識別子 in 目録の識別子list {
            let 塊 = 新しい塊map.get(&識別子).or_else(|| 前の件の塊map.get(&識別子)).ok_or(件の読み込みの中断::内容不備)?;
            塊list.push(塊.clone());
        }
        let 容れ物に書いた塊の識別子と大きさ = 容れ物に書いた塊::try_from読んだ識別子と大きさ(候補.iter候補までの識別子(), 候補.構造().本体の範囲().終わり())?;
        Ok(容れ物の読み込み結果::from列と容れ物に書いた塊の識別子と大きさ(
            頭と塊の列::from頭と塊list(頭, 塊list),
            容れ物に書いた塊の識別子と大きさ,
        ))
    }
}
