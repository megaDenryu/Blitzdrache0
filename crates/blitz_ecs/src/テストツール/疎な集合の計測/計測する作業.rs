//! 計測は、置き場の組のマクロで操作を生成した見本の世界の予約と反映を通す。走査の結果をblack_boxへ渡して最適化による消去を止める。

use std::hint::black_box;
use std::time::{Duration, Instant};

use super::計測の世界test準備::小さな状態を1つ飛ばしで予約する;
use crate::iter両方を持つ個体;
use crate::テストツール::見本の世界def::見本の世界;
use crate::テストツール::見本の世界test準備::位置を持つ世界を用意する;
use crate::テストツール::見本の世界の構造変更の予約def::見本の世界の構造変更の予約;
use crate::テストツール::見本の個体構成要素test準備::見本の位置;

pub(super) fn 反映を1体ずつ行う生成と破棄の所要時間を測る(個体数: u32) -> Duration {
    let mut 世界 = 見本の世界::new();
    let mut 予約 = 見本の世界の構造変更の予約::default();
    let 開始 = Instant::now();
    for _ in 0..個体数 {
        let 個体 = 予約.生成と破棄.個体の生成を予約する(&mut 世界.生存台帳);
        assert!(予約.位置.try_追加を予約する(&世界.位置, 個体, 見本の位置::new([1.0, 2.0, 3.0])).is_ok());
        black_box(世界.apply構造変更(&mut 予約));
        予約.生成と破棄.破棄を予約する(個体);
        black_box(世界.apply構造変更(&mut 予約));
    }
    開始.elapsed()
}

pub(super) fn まとめての生成と破棄の所要時間を測る(個体数: u32) -> Duration {
    let 開始 = Instant::now();
    let (mut 世界, mut 予約, 個体list) = 位置を持つ世界を用意する(個体数);
    for 個体 in &個体list {
        予約.生成と破棄.破棄を予約する(*個体);
    }
    black_box(世界.apply構造変更(&mut 予約));
    開始.elapsed()
}

pub(super) fn ひとつの型の走査の所要時間を測る(個体数: u32) -> Duration {
    let (世界, _, _) = 位置を持つ世界を用意する(個体数);
    let 開始 = Instant::now();
    let mut 合計 = 0.0_f64;
    for (_, 位置) in 世界.位置.iter実行時個体idの昇順() {
        合計 += 位置.成分の和();
    }
    let 所要時間 = 開始.elapsed();
    black_box(合計);
    所要時間
}

pub(super) fn ふたつの型の問い合わせの所要時間を測る(個体数: u32) -> Duration {
    let (mut 世界, mut 予約, 個体list) = 位置を持つ世界を用意する(個体数);
    小さな状態を1つ飛ばしで予約する(&世界.小さな状態, &mut 予約.小さな状態, &個体list);
    世界.apply構造変更(&mut 予約);
    let 開始 = Instant::now();
    let mut 合計 = 0.0_f64;
    for (_, 位置, 状態) in iter両方を持つ個体(世界.位置.iter実行時個体idの昇順(), 世界.小さな状態.iter実行時個体idの昇順()) {
        合計 += 位置.成分の和() + f64::from(状態.残り体力());
    }
    let 所要時間 = 開始.elapsed();
    black_box(合計);
    所要時間
}

pub(super) fn 追加と削除の所要時間を測る(個体数: u32) -> Duration {
    let (mut 世界, mut 予約, 個体list) = 位置を持つ世界を用意する(個体数);
    let 開始 = Instant::now();
    小さな状態を1つ飛ばしで予約する(&世界.小さな状態, &mut 予約.小さな状態, &個体list);
    black_box(世界.apply構造変更(&mut 予約));
    for 個体 in 個体list.iter().step_by(2) {
        予約.小さな状態.削除を予約する(*個体);
    }
    black_box(世界.apply構造変更(&mut 予約));
    開始.elapsed()
}
