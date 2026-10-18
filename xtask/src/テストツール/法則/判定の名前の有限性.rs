//! 大小を課す3つの口が、非数と両向きの無限大を1つも通さないことを守る。非数だけを `partial_cmp` の `None` で落とす形は、負の無限大をどんな上限も下回って合格させ、正の無限大をどんな下限も上回って合格させる。
//! 参照: `xtask/src/acceptance/判定の名前def/順序を課すこと.rs`

#![allow(clippy::unwrap_used)]

use crate::acceptance::判定の名前;

const 判定名: 判定の名前 = 判定の名前::from定数("有限性の反証");

const 有限でない実測一覧: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

#[test]
fn 上限を課す口は非数と正負の無限大をどれも上限を満たしたものとして通さない() {
    for 実測 in 有限でない実測一覧 {
        let 誤り = 判定名.try_上限を課す(実測, 1.0).unwrap_err().to_string();
        assert!(誤り.contains("有限でない"), "実測{実測}が上限を素通りした: {誤り}");
    }
}

#[test]
fn 下限を課す口は非数と正負の無限大をどれも下限を満たしたものとして通さない() {
    for 実測 in 有限でない実測一覧 {
        let 誤り = 判定名.try_下限を課す(実測, 1.0).unwrap_err().to_string();
        assert!(誤り.contains("有限でない"), "実測{実測}が下限を素通りした: {誤り}");
    }
}

#[test]
fn 許容の範囲を課す口は非数と正負の無限大をどれも範囲の内側として通さない() {
    for 実測 in 有限でない実測一覧 {
        let 誤り = 判定名.try_許容の範囲を課す(実測, 0.0, 1.0).unwrap_err().to_string();
        assert!(誤り.contains("有限でない"), "実測{実測}が許容の範囲を素通りした: {誤り}");
    }
}
