//! 新しい必要集合を反映し、開始すべき読込と解除を決定的に返す。

use std::collections::HashSet;

use super::{チャンク台帳, チャンク記録};
use crate::チャンク座標;

use crate::streaming::{
    チャンク予算候補def::チャンク予算候補, チャンク台帳の更新errordef::チャンク台帳の更新Error, チャンク状態def::チャンク状態, チャンク要求def::チャンク要求, チャンク集合差分def::チャンク集合差分
};

impl チャンク台帳 {
    pub fn try_apply必要集合(&mut self, 必要集合: &[チャンク予算候補]) -> Result<チャンク集合差分, チャンク台帳の更新Error> {
        check重複(必要集合)?;
        for 記録 in self.登録一覧.values_mut() {
            記録.必要 = false;
        }
        let mut 読込要求一覧 = Vec::new();
        for 候補 in 必要集合 {
            self.必要にする(*候補, &mut 読込要求一覧);
        }
        let 解除要求一覧 = self.apply不要();
        Ok(チャンク集合差分::new(読込要求一覧, 解除要求一覧))
    }

    /// 注意: 既存記録のメモリ量は更新しない。準備完了で実測へ置き換えた値を、再要求に付いた見積で上書きしてしまうためである。
    /// 解除待ちの記録は必要へ戻すだけで段階は戻さない。実破棄が報告されて台帳から消えた後、次の反映で新しい読込として登録し直す。
    fn 必要にする(&mut self, 候補: チャンク予算候補, 読込要求一覧: &mut Vec<チャンク要求>) {
        let 要求 = 候補.要求();
        let 座標 = 要求.座標();
        match self.登録一覧.get_mut(&座標) {
            Some(記録) => {
                記録.必要 = true;
                記録.要求 = 要求;
            }
            None => {
                self.登録一覧.insert(
                    座標,
                    チャンク記録 {
                        要求,
                        状態: チャンク状態::読込待ち,
                        必要: true,
                        メモリ量: 候補.メモリ量(),
                    },
                );
                読込要求一覧.push(要求);
            }
        }
    }

    fn apply不要(&mut self) -> Vec<チャンク座標> {
        let mut 即時削除 = Vec::new();
        let mut 解除要求一覧 = Vec::new();
        for (座標, 記録) in &mut self.登録一覧 {
            if 記録.必要 {
                continue;
            }
            match 記録.状態 {
                チャンク状態::読込待ち | チャンク状態::準備済み => 即時削除.push(*座標),
                チャンク状態::フレーム反映待ち | チャンク状態::常駐 => {
                    記録.状態 = チャンク状態::解除待ち;
                    解除要求一覧.push(*座標);
                }
                チャンク状態::読込中 | チャンク状態::GPU転送中 | チャンク状態::解除待ち => {}
            }
        }
        for 座標 in 即時削除 {
            self.登録一覧.remove(&座標);
        }
        解除要求一覧.sort_by_key(|座標| 座標.番号を返す());
        解除要求一覧
    }
}

fn check重複(必要集合: &[チャンク予算候補]) -> Result<(), チャンク台帳の更新Error> {
    let mut 座標一覧 = HashSet::with_capacity(必要集合.len());
    for 候補 in 必要集合 {
        let 座標 = 候補.要求().座標();
        if !座標一覧.insert(座標) {
            return Err(チャンク台帳の更新Error::必要座標重複(座標));
        }
    }
    Ok(())
}
