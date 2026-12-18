//! @contract 個体どうしが最小間隔以上離れ、最小間隔が細かいと個体の数が1500個で打ち切られる。
#![allow(clippy::unwrap_used)]

use blitz_math::メートル;

use super::散布の個体の位置test準備::設定;

#[test]
fn 最小間隔が細かいと1500個で打ち切る() {
    assert_eq!(設定(2.0, 42).try_calc個体の位置(メートル::new(256.0), &[]).unwrap().len(), 1500);
}

#[test]
fn 個体どうしは最小間隔以上離れる() {
    let 位置list = 設定(2.0, 42).try_calc個体の位置(メートル::new(256.0), &[]).unwrap();
    for (番号, 一つ) in 位置list.iter().enumerate() {
        assert!(位置list[番号 + 1..].iter().all(|相手| 一つ.水平の距離(*相手).値() >= 2.0), "{番号}番の個体が最小間隔より近い");
    }
}
