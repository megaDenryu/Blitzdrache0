//! 成長の時計。全部の区画の植物が同じ値を読む、育ちの進みと揺れの位相を持つ。

use std::time::{Duration, Instant};

use blitz_art_nouveau_ornament::植物::経過秒;

const 育ち切る秒: f64 = 22.0; // モックの成長の時計と同じ
const 刻みの上限: Duration = Duration::from_millis(100); // 起動の重い処理で描画が止まったあいだに、育ち切って育つ姿が見えなくなるのを防ぐ

/// 成長の時計とは、描画のたびに前の描画からの刻みを足して進める成長度(0〜1)と、最初の描画からの経過を持つ値のことである。
/// 刻みは0.1秒で切り、22秒で育ち切る。モックの `成長の時計.js` と同じ。
#[derive(Debug, Default)]
pub(super) struct 成長の時計 {
    成長度: f64,
    経過: Duration,
    最初の描画: Option<Instant>,
    前の描画: Option<Instant>,
}

impl 成長の時計 {
    /// 描く前の時刻で時計を進める。最初の描画では刻みを0にする。
    pub(super) fn update描く前の時刻(&mut self, 今: Instant) {
        let 刻み = self.前の描画.map_or(Duration::ZERO, |前| 今.saturating_duration_since(前).min(刻みの上限));
        self.成長度 = (self.成長度 + 刻み.as_secs_f64() / 育ち切る秒).min(1.0);
        let 最初 = *self.最初の描画.get_or_insert(今);
        self.経過 = 今.saturating_duration_since(最初);
        self.前の描画 = Some(今);
    }

    /// ページ全体の成長度(0〜1)。
    pub(super) const fn 成長度(&self) -> f64 {
        self.成長度
    }

    /// 育っている最中か。
    pub(super) fn 育っているか(&self) -> bool {
        self.成長度 < 1.0
    }

    /// 最初の描画からの経過秒。揺れの位相に使う。
    pub(super) fn 経過秒(&self) -> 経過秒 {
        経過秒::from値(self.経過.as_secs_f64())
    }
}
