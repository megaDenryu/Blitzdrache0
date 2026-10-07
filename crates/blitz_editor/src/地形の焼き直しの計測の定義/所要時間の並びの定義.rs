//! 所要時間の並び: 地形の焼き直しの計測が描画ごとに測った1種類の所要時間を貯め、最後に中央値と最大を答える値。
//! 中央値は blitz_math のパーセンタイル値の求め方を呼ぶ(求め方の写しを持たない)。添字の規則は最後の添字を基準にした四捨五入であり、偶数件では真ん中の2件のうち後ろを選ぶ。

use std::time::Duration;

use blitz_design::{M不変データ, M観測};
use blitz_math::{パーセンタイル順位, 昇順に並べた標本列, 順位から添字を選ぶ規則};

/// 所要時間の並びとは、同じ種類の所要時間を測った順に並べたもののことである。
#[derive(Default)]
pub(crate) struct 所要時間の並び {
    並び: Vec<Duration>,
}

impl 所要時間の並び {
    /// 測った所要時間を1件足す。
    pub(crate) fn 足す(&mut self, 所要時間: Duration) {
        self.並び.push(所要時間);
    }

    /// 足した件数。
    pub(crate) fn 件数(&self) -> usize {
        self.並び.len()
    }

    /// 並びを手放して、中央値と最大を求める。1件も無ければ無い。
    pub(crate) fn 中央値と最大を求める(mut self) -> Option<中央値と最大> {
        let 標本 = 昇順に並べた標本列::並べ替えて生成する(&mut self.並び);
        let 中央値 = 標本.パーセンタイル値を求める(パーセンタイル順位::百分率から生成する(50.0), 順位から添字を選ぶ規則::最後の添字を基準にした四捨五入)?;
        Some(中央値と最大 { 中央値, 最大: 標本.最大()? })
    }
}

/// 中央値と最大とは、1種類の所要時間の並びの中央値と最大値の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 中央値と最大 {
    中央値: Duration,
    最大: Duration,
}

impl M不変データ for 中央値と最大 {}
impl M観測 for 中央値と最大 {}

impl 中央値と最大 {
    /// 中央値と最大を、1回の焼き直しで焼いたチャンクの数で割った値。1チャンクあたりの費用を報告するために使う。数が0か u32 に収まらなければ無い。
    pub(crate) fn チャンクの数で割った値(&self, チャンクの数: usize) -> Option<Self> {
        let 数 = u32::try_from(チャンクの数).ok()?;
        Some(Self {
            中央値: self.中央値.checked_div(数)?,
            最大: self.最大.checked_div(数)?,
        })
    }

    /// この中央値から、引く方の中央値を引いた値の表記。ミリ秒で小数第3位まで出す。引く方が長ければ0とする(描画の間隔はフェンス待機を含むため、起きるのは別々の描画の標本で中央値を取ったときの誤差だけである)。
    pub(crate) fn 中央値から引いた中央値の表記(&self, 引く方: &Self) -> String {
        format!("中央値{:.3}ミリ秒", ミリ秒(self.中央値.saturating_sub(引く方.中央値)))
    }

    /// 報告の行に出す表記。ミリ秒で小数第3位まで出す。
    pub(crate) fn 表記(&self) -> String {
        format!("中央値{:.3}ミリ秒・最大{:.3}ミリ秒", ミリ秒(self.中央値), ミリ秒(self.最大))
    }
}

// 所要時間を報告の行のためのミリ秒へ写す。表記の中だけで使い、値として持ち回らない。
fn ミリ秒(所要時間: Duration) -> f64 {
    所要時間.as_secs_f64() * 1000.0
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::time::Duration;

    use super::所要時間の並び;

    #[test]
    fn 中央値は真ん中の値で最大は最も長い値である() {
        let mut 並び = 所要時間の並び::default();
        [5, 1, 3, 9, 7].into_iter().for_each(|ミリ| 並び.足す(Duration::from_millis(ミリ)));
        let 結果 = 並び.中央値と最大を求める().unwrap();
        assert_eq!(結果.表記(), "中央値5.000ミリ秒・最大9.000ミリ秒");
        assert!(所要時間の並び::default().中央値と最大を求める().is_none());
    }
}
