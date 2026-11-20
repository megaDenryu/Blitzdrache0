//! 変位を持つ三角形: 記録した面を扇形に分割した三角形と、3つの角の変位と、面内の直交する方向を持つ不変の値。
//! 最近点の計算は、面内への射影が三角形内ならその点を、外なら3辺それぞれの最近点のうち最短の点を使う。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置, 変位, 方向};

use super::三角形の辺kinddef::三角形の辺Kind;
use super::三角形の重心座標def::三角形の重心座標;
use super::写し直しの距離def::写し直しの距離;
use super::最近点の変位def::最近点の変位;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 変位を持つ三角形 {
    角list: [位置<ローカル>; 3],
    変位list: [変位<ローカル>; 3],
    辺の方向list: [方向<ローカル>; 3],
    面内の垂直方向: 方向<ローカル>,
}

impl M不変Data for 変位を持つ三角形 {}
impl MValueObject for 変位を持つ三角形 {}

impl 変位を持つ三角形 {
    // 角0から出る2本の辺を同じ比で伸縮し、三角形の面積の2倍と成分の最大絶対値の2乗との比が1e-6以下なら面積がほぼ零とする。
    pub(super) fn from角と変位(角list: [位置<ローカル>; 3], 変位list: [変位<ローカル>; 3]) -> Option<Self> {
        let 底辺 = 角list[1] - 角list[0];
        let 斜辺 = 角list[2] - 角list[0];
        let 基準 = calc最大成分(底辺).max(calc最大成分(斜辺));
        let 比 = 1.0 / 基準;
        if !比.is_finite() || 基準 <= 0.0 {
            return None;
        }
        let 底辺 = 底辺.比で伸ばす(比);
        let 斜辺 = 斜辺.比で伸ばす(比);
        let 面積 = 底辺.外積(&斜辺);
        if 面積.長さ().値() <= 1.0e-6 {
            return None;
        }
        let 底辺の方向 = 底辺.try_calc単位方向().ok()?;
        let 法線 = 面積.try_calc単位方向().ok()?;
        let 面内の垂直方向 = 法線.try_calc直交する方向(&底辺の方向).ok()?;
        let 辺の方向list = [底辺の方向, (斜辺 - 底辺).try_calc単位方向().ok()?, (-斜辺).try_calc単位方向().ok()?];
        Some(Self {
            角list,
            変位list,
            辺の方向list,
            面内の垂直方向,
        })
    }

    pub(super) fn 角list(&self) -> &[位置<ローカル>; 3] {
        &self.角list
    }

    pub(super) fn calc最近点の距離と変位(&self, 対象: 位置<ローカル>) -> 最近点の変位 {
        if let Some(重み) = self.find面の内側の重み(対象) {
            return self.calc距離と変位(対象, 重み);
        }
        let mut 最近点 = self.calc距離と変位(対象, 三角形の重心座標::from辺の比(三角形の辺Kind::第1から第2, 0.0));
        for (辺の種類, 方向) in [三角形の辺Kind::第1から第2, 三角形の辺Kind::第2から第3, 三角形の辺Kind::第3から第1].into_iter().zip(self.辺の方向list) {
            let 始点 = 辺の種類.始点の角の添字();
            let 終点 = 辺の種類.終点の角の添字();
            let 辺 = self.角list[終点] - self.角list[始点];
            let 比 = ((対象 - self.角list[始点]).方向に沿う長さ(方向) / 辺.方向に沿う長さ(方向)).clamp(0.0, 1.0);
            let 重み = 三角形の重心座標::from辺の比(辺の種類, 比);
            let 候補 = self.calc距離と変位(対象, 重み);
            if 候補.距離() < 最近点.距離() {
                最近点 = 候補;
            }
        }
        最近点
    }

    fn find面の内側の重み(&self, 対象: 位置<ローカル>) -> Option<三角形の重心座標> {
        let 底辺 = self.角list[1] - self.角list[0];
        let 斜辺 = self.角list[2] - self.角list[0];
        let 相対位置 = 対象 - self.角list[0];
        三角形の重心座標::from面内への射影(底辺, 斜辺, 相対位置, self.辺の方向list[0], self.面内の垂直方向)
    }

    fn calc距離と変位(&self, 対象: 位置<ローカル>, 重み: 三角形の重心座標) -> 最近点の変位 {
        let 最近点 = self.角list[0].変位を足す((self.角list[1] - self.角list[0]).比で伸ばす(重み.第2の重み()) + (self.角list[2] - self.角list[0]).比で伸ばす(重み.第3の重み()));
        let 変位 = self.変位list[0].比で伸ばす(重み.第1の重み()) + self.変位list[1].比で伸ばす(重み.第2の重み()) + self.変位list[2].比で伸ばす(重み.第3の重み());
        最近点の変位::from距離と変位(写し直しの距離::from2点(対象, 最近点), 変位)
    }
}

// 共通の縮尺を選ぶための成分の最大絶対値。blitz_mathにこの演算が無いため、三角形の計算内に閉じる。
fn calc最大成分(変位: 変位<ローカル>) -> f32 {
    変位.x().値().abs().max(変位.y().値().abs()).max(変位.z().値().abs())
}
