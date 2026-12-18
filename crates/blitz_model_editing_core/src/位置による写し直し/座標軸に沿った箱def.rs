//! @explain 座標軸に沿った箱: ローカルの位置を囲む、座標軸に沿った直方体。位置が1つも無いときは箱を持たない。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, ローカル, 位置};

use super::箱の分割軸kind::箱の分割軸Kind;
use super::距離の2乗def::距離の2乗;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 座標軸に沿った箱 {
    最小: 位置<ローカル>,
    最大: 位置<ローカル>,
}

impl M不変Data for 座標軸に沿った箱 {}
impl MValueObject for 座標軸に沿った箱 {}

impl 座標軸に沿った箱 {
    // @explain @purpose 最初の位置と、残りの位置の全部を囲む箱。位置が1つ以上あることを引数で示すので、箱を持たない場合が無い。
    pub(super) fn from最初の位置と残り(最初の位置: 位置<ローカル>, 残りの位置list: impl IntoIterator<Item = 位置<ローカル>>) -> Self {
        let mut 最小 = 最初の位置;
        let mut 最大 = 最初の位置;
        for 位置 in 残りの位置list {
            最小 = calc成分ごとに小さい位置(最小, 位置);
            最大 = calc成分ごとに大きい位置(最大, 位置);
        }
        Self { 最小, 最大 }
    }

    // @explain 位置の列を囲む箱。位置が1つも無ければ箱を持たない。
    pub(super) fn from位置list(位置list: impl IntoIterator<Item = 位置<ローカル>>) -> Option<Self> {
        let mut 位置list = 位置list.into_iter();
        let 最初の位置 = 位置list.next()?;
        Some(Self::from最初の位置と残り(最初の位置, 位置list))
    }

    // @explain 2つの箱の両方を囲む箱。
    pub(super) fn 囲む(self, 他: Self) -> Self {
        Self {
            最小: calc成分ごとに小さい位置(self.最小, 他.最小),
            最大: calc成分ごとに大きい位置(self.最大, 他.最大),
        }
    }

    pub(super) fn calc対角線の距離の2乗(self) -> 距離の2乗 {
        距離の2乗::from2点(self.最小, self.最大)
    }

    pub(super) fn 許容距離の2乗以内にあるか(self, 対象: 位置<ローカル>, 許容距離の2乗: 距離の2乗) -> bool {
        self.calc距離の2乗の下限(対象) <= 許容距離の2乗
    }

    pub(super) fn calc距離の2乗の下限(self, 対象: 位置<ローカル>) -> 距離の2乗 {
        距離の2乗::from箱の外の隔たり(対象, self.最小, self.最大)
    }

    pub(super) fn calc最長の軸(self) -> 箱の分割軸Kind {
        let mut 最長の軸 = 箱の分割軸Kind::横;
        for 軸 in [箱の分割軸Kind::縦, 箱の分割軸Kind::奥行き] {
            if self.calc軸の長さ(軸) > self.calc軸の長さ(最長の軸) {
                最長の軸 = 軸;
            }
        }
        最長の軸
    }

    pub(super) fn calc軸の中央(self, 軸: 箱の分割軸Kind) -> f64 {
        (f64::from(軸.成分(self.最小).値()) + f64::from(軸.成分(self.最大).値())) * 0.5
    }

    fn calc軸の長さ(self, 軸: 箱の分割軸Kind) -> f64 {
        f64::from(軸.成分(self.最大).値()) - f64::from(軸.成分(self.最小).値())
    }
}

fn calc成分ごとに小さい位置(左: 位置<ローカル>, 右: 位置<ローカル>) -> 位置<ローカル> {
    位置::new(calc小さい長さ(左.x(), 右.x()), calc小さい長さ(左.y(), 右.y()), calc小さい長さ(左.z(), 右.z()))
}

fn calc成分ごとに大きい位置(左: 位置<ローカル>, 右: 位置<ローカル>) -> 位置<ローカル> {
    位置::new(calc大きい長さ(左.x(), 右.x()), calc大きい長さ(左.y(), 右.y()), calc大きい長さ(左.z(), 右.z()))
}

fn calc小さい長さ(左: メートル, 右: メートル) -> メートル {
    if 左 < 右 { 左 } else { 右 }
}

fn calc大きい長さ(左: メートル, 右: メートル) -> メートル {
    if 左 > 右 { 左 } else { 右 }
}
