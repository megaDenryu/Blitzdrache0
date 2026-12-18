//! @explain @contract 必要性と非同期処理状態をチャンク座標ごとに一意管理する台帳。1件ごとの状態遷移の検査と使用量の導出は、`チャンク台帳の項目`が持つ。
//!
//! 注意: 台帳は退避の計画を持たない。誰を犠牲にするかは収容規則が決め、台帳は項目の走査だけを貸し、決まった退避を状態遷移の検査つきの経路で適用する。

#[path = "チャンク台帳def/transitions.rs"]
mod transitions;
#[path = "チャンク台帳def/update.rs"]
mod update;
#[path = "チャンク台帳def/usage.rs"]
mod usage;
#[path = "チャンク台帳def/チャンク台帳の項目def.rs"]
mod チャンク台帳の項目def;

use std::collections::HashMap;

use crate::チャンク座標;

use super::{ストリーミングメモリ量def::ストリーミングメモリ量, チャンク状態def::チャンク状態};
pub(super) use チャンク台帳の項目def::チャンク台帳の項目;

#[derive(Debug)]
pub struct チャンク台帳 {
    登録map: HashMap<チャンク座標, チャンク台帳の項目>,
}

impl チャンク台帳 {
    pub fn empty() -> Self {
        Self { 登録map: HashMap::new() }
    }

    pub fn 状態を参照する(&self, 座標: チャンク座標) -> Option<チャンク状態> {
        self.登録map.get(&座標).map(|項目| 項目.状態())
    }

    /// @explain @purpose 項目が保持している量。RAMは準備完了以降は実測、VRAMは常に見積である。転送量の集計がGPUへ載せた量を知るために参照する。
    pub fn メモリ量を参照する(&self, 座標: チャンク座標) -> Option<ストリーミングメモリ量> {
        self.登録map.get(&座標).map(|項目| 項目.メモリ量())
    }

    pub fn 登録数(&self) -> usize {
        self.登録map.len()
    }

    /// @explain @purpose 状態が条件に合う座標を受け皿へ集める。受け皿を使い回す形にするのは、毎フレームの走査でヒープを再確保しないためである。
    /// 並びはチャンク座標の順序の小さい順である。ハッシュ表の走査順を実行ごとに変えて見せないため、集めた後に整列する。
    pub fn 状態が条件に合う座標を集める(&self, 条件: impl Fn(チャンク状態) -> bool, 受け皿: &mut Vec<チャンク座標>) {
        受け皿.clear();
        for (座標, 項目) in &self.登録map {
            if 条件(項目.状態()) {
                受け皿.push(*座標);
            }
        }
        受け皿.sort_unstable();
    }

    /// @explain @contract 全項目を読むだけの形で渡す。走査の順は不定であり、順に依らない計算(最大値の選び・合計)だけが読む。
    pub(super) fn iter項目(&self) -> impl Iterator<Item = &チャンク台帳の項目> {
        self.登録map.values()
    }
}
