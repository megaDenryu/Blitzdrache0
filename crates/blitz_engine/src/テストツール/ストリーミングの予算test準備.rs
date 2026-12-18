//! @explain @purpose 予算の公開の判定から、カタログの材料1件を受け入れる最小のRAMとVRAMを調べる。
//! 完了回収と同じフレームに読み込みが終わる場合もあるため、使用量の瞬間値でなく読込開始の有無を観測する。探りは1度だけ行い、結果を共有する。
#![allow(clippy::unwrap_used)]
use crate::テストツール::ストリーミングのチャンク世界test準備::{テストメタデータ, 後始末する, 見積の材料を替えた世界を作る};
use crate::テストツール::ストリーミング調停の動かし方test準備::{起動する, 進める};
use crate::{アセットメタデータ, ストリーミングメモリ量};
use std::sync::OnceLock;

pub(crate) fn calc材料の見積量(名前: &str, 材料: アセットメタデータ) -> ストリーミングメモリ量 {
    let (パス一覧, カタログ, 目録) = 見積の材料を替えた世界を作る(名前, vec![((0, 0), 材料)]);
    let mut 最小量 = [0; 2];
    for (軸, 最小) in 最小量.iter_mut().enumerate() {
        let (mut 下限, mut 上限) = (1, u64::MAX);
        while 下限 < 上限 {
            let 中間 = 下限 + (上限 - 下限) / 2;
            let 予算 = if 軸 == 0 {
                ストリーミングメモリ量::new(中間, u64::MAX)
            } else {
                ストリーミングメモリ量::new(u64::MAX, 中間)
            };
            let mut 調停 = 起動する(crate::テストツール::チャンク目録test準備::目録のコピーを作る(&目録), 予算, 0);
            if 進める(&mut 調停, &カタログ, 50.0).読込開始list().is_empty() {
                下限 = 中間 + 1;
            } else {
                上限 = 中間;
            }
        }
        *最小 = 上限;
    }
    後始末する(&パス一覧);
    ストリーミングメモリ量::new(最小量[0], 最小量[1])
}

pub(crate) fn calc見積量() -> ストリーミングメモリ量 {
    static 見積: OnceLock<ストリーミングメモリ量> = OnceLock::new();
    *見積.get_or_init(|| calc材料の見積量("d4b_budget_probe", テストメタデータ()))
}

pub(crate) fn 見積vramバイト数() -> u64 {
    calc見積量().vramバイト数
}
