//! 変位を持つ三角形: 写し直しの面を扇で分けた三角形と、3つの角の変位と、面内の直交する方向を持つ不変の値。
//! 最近点の計算は、面内への射影が三角形内ならその点を、外なら3辺それぞれの最近点のうち最短の点を使う。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置, 変位, 方向};

use super::写し直しの距離def::写し直しの距離;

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
        Some(Self { 角list, 変位list, 辺の方向list, 面内の垂直方向 })
    }

    pub(super) fn calc最近点の距離と変位(&self, 対象: 位置<ローカル>) -> (写し直しの距離, 変位<ローカル>) {
        if let Some(重み) = self.find面の内側の重み(対象) {
            return self.calc距離と変位(対象, 重み);
        }
        let mut 最近点 = self.calc距離と変位(対象, [1.0, 0.0, 0.0]);
        for ((始点, 終点), 方向) in [(0, 1), (1, 2), (2, 0)].into_iter().zip(self.辺の方向list) {
            let 辺 = self.角list[終点] - self.角list[始点];
            let 比 = ((対象 - self.角list[始点]).方向に沿う長さ(方向) / 辺.方向に沿う長さ(方向)).clamp(0.0, 1.0);
            let mut 重み = [0.0; 3];
            重み[始点] = 1.0 - 比;
            重み[終点] = 比;
            let 候補 = self.calc距離と変位(対象, 重み);
            if 候補.0 < 最近点.0 {
                最近点 = 候補;
            }
        }
        最近点
    }

    // 面内の直交する2方向へ射影して重心座標を求める。角の内積の差を使わず、細長い三角形での桁落ちを避ける。
    fn find面の内側の重み(&self, 対象: 位置<ローカル>) -> Option<[f32; 3]> {
        let 底辺 = self.角list[1] - self.角list[0];
        let 斜辺 = self.角list[2] - self.角list[0];
        let 相対位置 = 対象 - self.角list[0];
        let 第3の重み = 相対位置.方向に沿う長さ(self.面内の垂直方向) / 斜辺.方向に沿う長さ(self.面内の垂直方向);
        let 第2の重み = (相対位置.方向に沿う長さ(self.辺の方向list[0]) - 斜辺.方向に沿う長さ(self.辺の方向list[0]) * 第3の重み) / 底辺.方向に沿う長さ(self.辺の方向list[0]);
        let 重み = [1.0 - 第2の重み - 第3の重み, 第2の重み, 第3の重み];
        重み.iter().all(|重み| 重み.is_finite() && *重み >= 0.0).then_some(重み)
    }

    fn calc距離と変位(&self, 対象: 位置<ローカル>, 重み: [f32; 3]) -> (写し直しの距離, 変位<ローカル>) {
        let 最近点 = self.角list[0].変位を足す((self.角list[1] - self.角list[0]).比で伸ばす(重み[1]) + (self.角list[2] - self.角list[0]).比で伸ばす(重み[2]));
        let 変位 = self.変位list[0].比で伸ばす(重み[0]) + self.変位list[1].比で伸ばす(重み[1]) + self.変位list[2].比で伸ばす(重み[2]);
        (写し直しの距離::from2点(対象, 最近点), 変位)
    }
}

// 共通の縮尺を選ぶための成分の最大絶対値。blitz_mathにこの演算が無いため、三角形の計算内に閉じる。
fn calc最大成分(変位: 変位<ローカル>) -> f32 {
    変位.x().値().abs().max(変位.y().値().abs()).max(変位.z().値().abs())
}
