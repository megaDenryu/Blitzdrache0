//! 茎の定義。

use blitz_design::M不変Data;

use super::{付くもの, 茎の名前};
use crate::色::{リトグラフの色, 色};

/// 茎の定義とは、場面の定義に書く1本の茎の太さ・色・揺れ・育ち方と、その茎に付くものの列のことである。根の茎・子の茎・後から付ける茎が共有する。JS の `茎(定義)` に当たる。
/// 省いた値の既定は JS と同じで、読むメソッドが適用して返す(先の太さ0.8・芯の色は茎の中間色・揺れ1.5・遅れ0・速さ1)。
#[derive(Debug, Clone)]
pub struct 茎の定義 {
    名前: Option<茎の名前>,
    太さ: f64,
    先の太さ: Option<f64>,
    芯の色: Option<色>,
    揺れ: Option<f64>,
    遅れ: Option<f64>,
    速さ: Option<f64>,
    付くものlist: Vec<付くもの>,
}

impl M不変Data for 茎の定義 {}

impl 茎の定義 {
    /// 根元の太さから作る。何も付かず、ほかの値は既定である。
    pub fn from太さ(太さ: f64) -> Self {
        Self {
            名前: None,
            太さ,
            先の太さ: None,
            芯の色: None,
            揺れ: None,
            遅れ: None,
            速さ: None,
            付くものlist: Vec::new(),
        }
    }

    /// 根元の太さを決めた茎の定義。
    #[must_use]
    pub fn with太さ(mut self, 太さ: f64) -> Self {
        self.太さ = 太さ;
        self
    }

    /// 名前を決めた茎の定義。根の茎だけが後から付ける部品の付け先になれる。
    #[must_use]
    pub fn with名前(mut self, 名前: impl Into<茎の名前>) -> Self {
        self.名前 = Some(名前.into());
        self
    }

    /// 先の太さを決めた茎の定義。
    #[must_use]
    pub fn with先の太さ(mut self, 先の太さ: f64) -> Self {
        self.先の太さ = Some(先の太さ);
        self
    }

    /// 芯の色を決めた茎の定義。
    #[must_use]
    pub fn with芯の色(mut self, 芯の色: 色) -> Self {
        self.芯の色 = Some(芯の色);
        self
    }

    /// 揺れの大きさ(風の揺れに掛ける係数)を決めた茎の定義。
    #[must_use]
    pub fn with揺れ(mut self, 揺れ: f64) -> Self {
        self.揺れ = Some(揺れ);
        self
    }

    /// 伸び始める時刻の遅れを決めた茎の定義。
    #[must_use]
    pub fn with遅れ(mut self, 遅れ: f64) -> Self {
        self.遅れ = Some(遅れ);
        self
    }

    /// 伸びる速さ(1で基準の長さぶんを単位の時間で伸びる)を決めた茎の定義。
    #[must_use]
    pub fn with速さ(mut self, 速さ: f64) -> Self {
        self.速さ = Some(速さ);
        self
    }

    /// 付くものを1つ足した茎の定義。足した順に並ぶ。
    #[must_use]
    pub fn with付くもの(mut self, 付くもの: 付くもの) -> Self {
        self.付くものlist.push(付くもの);
        self
    }

    /// 名前。
    pub fn 名前(&self) -> Option<&茎の名前> {
        self.名前.as_ref()
    }

    /// 根元の太さ。
    pub const fn 太さ(&self) -> f64 {
        self.太さ
    }

    /// 先の太さ。省いたときは0.8である。
    pub fn 先の太さ(&self) -> f64 {
        self.先の太さ.unwrap_or(0.8)
    }

    /// 芯の色。省いたときは茎の中間色である。
    pub fn 芯の色(&self) -> 色 {
        self.芯の色.unwrap_or(リトグラフの色::茎の中間色)
    }

    /// 揺れの大きさ。省いたときは1.5である。
    pub fn 揺れ(&self) -> f64 {
        self.揺れ.unwrap_or(1.5)
    }

    /// 伸び始める時刻の遅れ。省いたときは0である。
    pub fn 遅れ(&self) -> f64 {
        self.遅れ.unwrap_or(0.0)
    }

    /// 伸びる速さ。省いたときは1である。
    pub fn 速さ(&self) -> f64 {
        self.速さ.unwrap_or(1.0)
    }

    /// 付くものの列。
    pub fn 付くものlist(&self) -> &[付くもの] {
        &self.付くものlist
    }
}
