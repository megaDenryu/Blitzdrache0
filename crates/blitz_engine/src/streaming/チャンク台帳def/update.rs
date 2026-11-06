//! 新しい必要集合を反映し、開始すべき読込と解除を決定的に返す。

use std::collections::{HashMap, HashSet};

use super::チャンク記録def::不要の反映結果;
use super::{チャンク台帳, チャンク記録};
use crate::チャンク座標;

use crate::streaming::{
    チャンク予算候補def::チャンク予算候補, チャンク台帳の更新errordef::チャンク台帳の更新Error, チャンク要求def::チャンク要求, チャンク集合差分def::チャンク集合差分
};

impl チャンク台帳 {
    pub fn try_apply必要集合(&mut self, 必要集合: &[チャンク予算候補]) -> Result<チャンク集合差分, チャンク台帳の更新Error> {
        check重複(必要集合)?;
        for 記録 in self.登録一覧.values_mut() {
            記録.必要を外す();
        }
        let mut 読込要求一覧 = Vec::new();
        for 候補 in 必要集合 {
            必要にする(&mut self.登録一覧, *候補, &mut 読込要求一覧);
        }
        let 解除要求一覧 = apply不要(&mut self.登録一覧);
        Ok(チャンク集合差分::new(読込要求一覧, 解除要求一覧))
    }
}

/// 既存の記録は必要へ戻すだけで保持量を更新しない(理由は記録の`再要求する`)。新しい座標は読込待ちで登録し、読込を要求する。
fn 必要にする(登録一覧: &mut HashMap<チャンク座標, チャンク記録>, 候補: チャンク予算候補, 読込要求一覧: &mut Vec<チャンク要求>) {
    let 要求 = 候補.要求();
    let 座標 = 要求.座標();
    match 登録一覧.get_mut(&座標) {
        Some(記録) => {
            if 記録.再要求する(要求) {
                読込要求一覧.push(要求);
            }
        }
        None => {
            登録一覧.insert(座標, チャンク記録::new(要求, 候補.メモリ量()));
            読込要求一覧.push(要求);
        }
    }
}

/// 必要でない記録の行き先を記録に決めさせ、即時に削除するものを取り除き、解除を予約したものを座標の番号順で返す。
fn apply不要(登録一覧: &mut HashMap<チャンク座標, チャンク記録>) -> Vec<チャンク座標> {
    let mut 即時削除 = Vec::new();
    let mut 解除要求一覧 = Vec::new();
    for (座標, 記録) in 登録一覧.iter_mut() {
        match 記録.不要を反映する() {
            不要の反映結果::台帳から削除する => 即時削除.push(*座標),
            不要の反映結果::解除を予約した => 解除要求一覧.push(*座標),
            不要の反映結果::変わらない => {}
        }
    }
    for 座標 in 即時削除 {
        登録一覧.remove(&座標);
    }
    解除要求一覧.sort_by_key(|座標| 座標.番号を返す());
    解除要求一覧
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
