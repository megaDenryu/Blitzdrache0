//! @explain 配置した茎。

use super::{伸びの時間, 姿を集める条件, 描くものの姿, 揺れる曲線, 茎の太さと色, 親の曲線, 配置した器官};
use crate::幾何::三次曲線;

/// @explain @contract 配置した茎とは、茎の定義をパネルの大きさに当てはめたもののことである。ピクセルの曲線・伸びる時間・付いている子の茎と器官を持つ。JS の `配置した茎` に当たる。
/// 時刻の単位は「基準の長さぶんの茎が伸びる時間」であり、子の茎と器官は、親の茎の先端が付け根に届いた時刻に育ち始める。この順を時刻の計算で保証するので、子が親より先に育つことはない。
#[derive(Debug, Clone)]
pub struct 配置した茎 {
    曲線: 揺れる曲線,
    時間: 伸びの時間,
    奥行き: u32,
    太さと色: 茎の太さと色,
    子の茎list: Vec<配置した茎>,
    器官list: Vec<配置した器官>,
}

impl 配置した茎 {
    /// @explain 付くものが無い茎を作る。付くものは、配置の中で後から足す。
    pub(super) const fn from曲線と時間(曲線: 揺れる曲線, 時間: 伸びの時間, 奥行き: u32, 太さと色: 茎の太さと色) -> Self {
        Self {
            曲線,
            時間,
            奥行き,
            太さと色,
            子の茎list: Vec::new(),
            器官list: Vec::new(),
        }
    }

    pub(super) fn 子の茎を足す(&mut self, 子: Self) {
        self.子の茎list.push(子);
    }

    pub(super) fn 器官を足す(&mut self, 器官: 配置した器官) {
        self.器官list.push(器官);
    }

    /// @explain 配置した茎の元の曲線(揺れていない)。
    pub(super) const fn 元の曲線(&self) -> &三次曲線 {
        self.曲線.元()
    }

    /// @explain 先端が茎の上の位置(0〜1)に届く時刻。
    pub(super) fn calc届く時刻(&self, 位置: f64) -> f64 {
        self.時間.calc届く時刻(位置)
    }

    /// @explain この茎と子孫のうち、いちばん遅く終わる時刻。JS の `calc終わる時刻` に当たる。
    pub(super) fn calc終わる時刻(&self) -> f64 {
        let 茎の終わり = self.時間.calc終わる時刻();
        let 器官の終わり = self.器官list.iter().fold(茎の終わり, |終わり, 器官| 終わり.max(器官.calc終わる時刻()));
        self.子の茎list.iter().fold(器官の終わり, |終わり, 子| 終わり.max(子.calc終わる時刻()))
    }

    /// @explain @contract 時刻での姿を、描く順に並べる前の描くものとして集める。伸びが0以下の茎は、子孫ごと何も集めない。
    pub(super) fn 根の姿を集める<'a>(&'a self, 条件: &姿を集める条件, 姿list: &mut Vec<描くものの姿<'a>>) {
        self.姿を集める(None, 条件, 姿list);
    }

    /// @explain 親の曲線を受けて、付け根ごと親と一緒に揺らして集める。
    fn 姿を集める<'a>(&'a self, 親: Option<&親の曲線>, 条件: &姿を集める条件, 姿list: &mut Vec<描くものの姿<'a>>) {
        let 伸び = self.時間.calc伸び(条件.時刻);
        if 伸び <= 0.0 {
            return;
        }
        let 曲線 = self.曲線.calc揺れた曲線(親, 条件.基準の揺れ);
        姿list.push(描くものの姿::茎(self.太さと色.to茎の姿(self.奥行き, 曲線, 伸び)));
        姿list.extend(self.器官list.iter().filter_map(|器官| 器官.calc姿(self.奥行き, &曲線, 伸び, 条件)).map(描くものの姿::器官));
        let 自分 = 親の曲線::from元と揺れた(*self.曲線.元(), 曲線);
        for 子 in &self.子の茎list {
            子.姿を集める(Some(&自分), 条件, 姿list);
        }
    }
}
