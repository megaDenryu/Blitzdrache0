//! 鏡に写す設定: 鏡に写す層が持つ、軸と鏡の面の位置。検めて作る。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;
use blitz_math::メートル;

use crate::鏡に写す設定の生成Error;

const 面の位置の上限: メートル = メートル::new(10000.0);
const 面の位置の下限: メートル = メートル::new(-10000.0);

/// 鏡に写す設定とは、鏡に写す層が持つ、鏡の面の法線の軸と、その軸の上での鏡の面の位置のことである。
/// 鏡の面は、軸に垂直で、原点を基準とするモデルの座標で軸の上の位置が面の位置である平面であり、位置の絶対値は10000メートル以下にする。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 鏡に写す設定 {
    軸: 座標軸,
    面の位置: メートル,
}

impl M不変Data for 鏡に写す設定 {}
impl MValueObject for 鏡に写す設定 {}

impl 鏡に写す設定 {
    /// 軸と鏡の面の位置を検めて、鏡に写す設定を作る。面の位置の絶対値が10000メートルを超えれば拒む。
    pub fn try_from軸と面の位置(軸: 座標軸, 面の位置: メートル) -> Result<Self, 鏡に写す設定の生成Error> {
        if 面の位置 < 面の位置の下限 || 面の位置 > 面の位置の上限 {
            return Err(鏡に写す設定の生成Error::面の位置が範囲の外 { 面の位置 });
        }
        Ok(Self { 軸, 面の位置 })
    }

    /// 鏡の面の法線の軸。
    pub fn 軸(&self) -> 座標軸 {
        self.軸
    }

    /// 鏡の面の、軸の上での位置。
    pub fn 面の位置(&self) -> メートル {
        self.面の位置
    }
}
