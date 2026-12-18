//! @explain 成長の時計。全部の区画の植物が参照する、成長度と揺れの位相を持つ。

use std::time::{Duration, Instant};

use blitz_art_nouveau_ornament::植物::経過秒;

const 育ち切るまでの秒数: f64 = 22.0; // モックの成長の時計と同じ
const 刻みの上限: Duration = Duration::from_millis(100); // 起動の重い処理で描画が止まったあいだに、育ち切って育つ姿が見えなくなるのを防ぐ

#[derive(Debug, Clone, Copy)]
struct 描画の時刻 {
    最初: Instant,
    前回: Instant,
}

/// @explain @contract @external 成長の時計とは、描画のたびに前回の描画からの刻みを足して進める成長度(0〜1)と、最初の描画からの経過時間を持つ値のことである。
/// 刻みの上限は0.1秒とし、22秒で育ち切る。モックの `成長の時計.js` と同じ。
#[derive(Debug, Default)]
pub(super) struct 成長の時計 {
    成長度: f64,
    時刻: Option<描画の時刻>,
}

impl 成長の時計 {
    /// @explain @contract 描く前の時刻で時計を進める。最初の描画では刻みを0にする。
    pub(super) fn update成長(&mut self, 今: Instant) {
        let (最初, 刻み) = match self.時刻 {
            Some(時刻) => (時刻.最初, 今.saturating_duration_since(時刻.前回).min(刻みの上限)),
            None => (今, Duration::ZERO),
        };
        self.成長度 = (self.成長度 + 刻み.as_secs_f64() / 育ち切るまでの秒数).min(1.0);
        self.時刻 = Some(描画の時刻 { 最初, 前回: 今 });
    }

    /// @explain ページ全体の成長度(0〜1)。
    pub(super) const fn 成長度(&self) -> f64 {
        self.成長度
    }

    pub(super) fn 育っているか(&self) -> bool {
        self.成長度 < 1.0
    }

    /// @explain 最初の描画から前回の描画までの経過秒。揺れの位相に使う。
    pub(super) fn 経過秒(&self) -> 経過秒 {
        let 経過 = self.時刻.map_or(Duration::ZERO, |時刻| 時刻.前回.saturating_duration_since(時刻.最初));
        経過秒::from値(経過.as_secs_f64())
    }
}
