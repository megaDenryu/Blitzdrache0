//! 部品とカタログの試験の材料。接合点1つ・接合点の束から成る部品定義・積層の鎖で噛み合う2部品のカタログを作る。
//!
//! 試験の本体と分けているのは、変わる理由が違うためである。材料は接合点の型の作り方が変わると変わり、
//! 試験は組み立て器の不変条件が増えると増える。木の試験が`tree_fixture`と`tree_catalog_fixture`を持つのと同じ形である。

#![cfg(test)]
#![allow(clippy::unwrap_used)]

use blitz_math::{メートル, 位置, 方向, 部品ローカル};

use crate::joint::{接合点, 接合点名, 接合種別, 接合面の姿勢, 接合面の形と寸法};

use super::catalog_builder::部品カタログ組み立て器;
use super::definition::部品定義;
use super::part_id::部品ID;

pub(super) fn 接合点を作る(名前: &str, 種別: 接合種別, 上向きか: bool) -> 接合点 {
    let 天地の符号 = if 上向きか { 1.0 } else { -1.0 };
    let 向き = 方向::try_new(0.0, 天地の符号, 0.0).unwrap();
    let 姿勢 = 接合面の姿勢::try_new(向き, 方向::try_new(0.0, 0.0, 1.0).unwrap()).unwrap();
    接合点::new(
        接合点名::try_new(名前).unwrap(),
        種別,
        位置::<部品ローカル>::new(メートル::new(0.0), メートル::new(0.0), メートル::new(0.0)),
        姿勢,
        接合面の形と寸法::try_from矩形の幅と高さ(メートル::new(6.0), メートル::new(5.0)).unwrap(),
    )
}

pub(super) fn 部品を作る(接合点一覧: Vec<接合点>) -> 部品定義 {
    部品定義::try_new(接合点一覧).unwrap()
}

/// 実データの積層の鎖(基礎の上面と2階の下面)。対の相手が揃っている最小のカタログである。
pub(super) fn 基礎と2階のカタログを組む() -> 部品カタログ組み立て器 {
    let mut 組み立て器 = 部品カタログ組み立て器::empty();
    組み立て器.try_部品を1つ積む(部品ID::try_new("基礎").unwrap(), 部品を作る(vec![接合点を作る("上面", 接合種別::上面積層, true)])).unwrap();
    組み立て器.try_部品を1つ積む(部品ID::try_new("2階").unwrap(), 部品を作る(vec![接合点を作る("下面", 接合種別::下面積層, false)])).unwrap();
    組み立て器
}
