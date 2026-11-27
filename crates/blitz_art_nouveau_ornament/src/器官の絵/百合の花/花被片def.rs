//! 奥と手前の花被片の配置と寸法。

use blitz_design::M不変Data;

use super::花弁::{self, 花弁の形};
use crate::器官の絵::器官の寸法;
use crate::幾何::角;
use crate::描く操作の列::{拡大の倍率, 描く操作の列};
use crate::補間と乱数::補間;

#[derive(Debug, Clone)]
pub(super) struct 花被片 {
    寸法: 器官の寸法,
    広がり: 角,
    咲き具合: f64,
    種: u32,
}

impl M不変Data for 花被片 {}

/// 花弁が内花被片か外花被片かを表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 花被片の位置 {
    内側,
    外側,
}

impl M不変Data for 花被片の位置 {}

#[derive(Clone, Copy)]
struct 長さと幅の倍率 {
    長さ: f64,
    幅: f64,
}

impl M不変Data for 長さと幅の倍率 {}

impl 花被片 {
    pub(super) const fn from寸法と広がりと咲き具合と種(寸法: 器官の寸法, 広がり: 角, 咲き具合: f64, 種: u32) -> Self {
        Self { 寸法, 広がり, 咲き具合, 種 }
    }

    pub(super) fn 奥を描く(&self, 列: &mut 描く操作の列) {
        let 回す角list = [-self.広がり.ラジアン() * 0.92, 0.0, self.広がり.ラジアン() * 0.92];
        for (番号, 回す角) in (0_u32..).zip(回す角list) {
            列.状態を積む();
            列.回転する(角::fromラジアン(回す角));
            let 反り返り = if 番号 == 1 { 0.0 } else { 回す角.signum() * 0.5 };
            let 寸法 = 器官の寸法::from長さ(self.寸法.長さ() * 0.96).with幅(self.寸法.幅() * 0.92);
            花弁::描く(
                列,
                花弁の形 {
                    寸法, 反り返り, 咲き具合: self.咲き具合
                },
                花被片の位置::外側,
                self.種.wrapping_add(番号 * 17),
            );
            列.状態を戻す();
        }
    }

    pub(super) fn 手前を描く(&self, 列: &mut 描く操作の列) {
        let 内花被片list = [
            (-self.広がり.ラジアン() * 0.52, 長さと幅の倍率 { 長さ: 1.04, 幅: 1.06 }, -0.6),
            (self.広がり.ラジアン() * 0.52, 長さと幅の倍率 { 長さ: 1.04, 幅: 1.06 }, 0.6),
            (0.0, 長さと幅の倍率 { 長さ: 0.88, 幅: 1.0 }, 0.15),
        ];
        for (番号, (回す角, 倍率, 反り返り)) in (0_u32..).zip(内花被片list) {
            列.状態を積む();
            列.回転する(角::fromラジアン(回す角));
            if 番号 == 2 {
                let 縦の倍率 = 補間::calc線形補間(1.0, 0.78, 補間::calc減速の補間(self.咲き具合));
                列.拡大する(拡大の倍率::from横と縦(1.0, 縦の倍率));
            }
            let 寸法 = 器官の寸法::from長さ(self.寸法.長さ() * 倍率.長さ).with幅(self.寸法.幅() * 倍率.幅);
            let 種 = self.種.wrapping_add(100).wrapping_add(番号 * 29);
            花弁::描く(
                列,
                花弁の形 {
                    寸法, 反り返り, 咲き具合: self.咲き具合
                },
                花被片の位置::内側,
                種,
            );
            列.状態を戻す();
        }
    }
}
