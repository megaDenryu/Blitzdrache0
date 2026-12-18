//! @explain 新しい必要集合を反映し、開始すべき読込と解除を決定的に返す。

use std::collections::HashSet;

use super::チャンク台帳の項目def::不要項目の反映結果;
use super::{チャンク台帳, チャンク台帳の項目};
use crate::チャンク座標;

use crate::streaming::{チャンク予算候補def::チャンク予算候補, チャンク台帳の更新error::チャンク台帳の更新Error, チャンク要求def::チャンク要求, チャンク集合差分def::チャンク集合差分};

impl チャンク台帳 {
    pub fn try_apply必要集合(&mut self, 必要集合: &[チャンク予算候補]) -> Result<チャンク集合差分, チャンク台帳の更新Error> {
        check重複(必要集合)?;
        for 項目 in self.登録map.values_mut() {
            項目.必要を外す();
        }
        let mut 読込要求一覧 = Vec::new();
        for 候補 in 必要集合 {
            self.候補を必要にする(*候補, &mut 読込要求一覧);
        }
        let 解除要求一覧 = self.不要な項目を整理して解除要求を返す();
        Ok(チャンク集合差分::new(読込要求一覧, 解除要求一覧))
    }

    /// @explain 既存の項目は必要へ戻すだけで保持量を更新しない(理由は項目の`再要求する`)。新しい座標は読込待ちで登録し、読込を要求する。
    fn 候補を必要にする(&mut self, 候補: チャンク予算候補, 読込要求一覧: &mut Vec<チャンク要求>) {
        let 要求 = 候補.要求();
        let 座標 = 要求.座標();
        match self.登録map.get_mut(&座標) {
            Some(項目) => {
                if 項目.再要求する(要求) {
                    読込要求一覧.push(要求);
                }
            }
            None => {
                self.登録map.insert(座標, チャンク台帳の項目::new(要求, 候補.メモリ量()));
                読込要求一覧.push(要求);
            }
        }
    }

    /// @explain 必要でない項目の行き先を項目に決めさせ、即時に削除するものを取り除き、解除を予約したものを座標の番号順で返す。
    fn 不要な項目を整理して解除要求を返す(&mut self) -> Vec<チャンク座標> {
        let mut 即時削除 = Vec::new();
        let mut 解除要求一覧 = Vec::new();
        for (座標, 項目) in self.登録map.iter_mut() {
            match 項目.不要を反映する() {
                不要項目の反映結果::即時削除 => 即時削除.push(*座標),
                不要項目の反映結果::解除の予約 => 解除要求一覧.push(*座標),
                不要項目の反映結果::変化なし => {}
            }
        }
        for 座標 in 即時削除 {
            self.登録map.remove(&座標);
        }
        解除要求一覧.sort_by_key(|座標| 座標.番号を返す());
        解除要求一覧
    }
}

fn check重複(必要集合: &[チャンク予算候補]) -> Result<(), チャンク台帳の更新Error> {
    let mut 座標set = HashSet::with_capacity(必要集合.len());
    for 候補 in 必要集合 {
        let 座標 = 候補.要求().座標();
        if !座標set.insert(座標) {
            return Err(チャンク台帳の更新Error::必要座標重複(座標));
        }
    }
    Ok(())
}
