//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「6. 光・影の多段・点光源の影」

#![allow(clippy::unwrap_used)]

use crate::{ライティング入力Error, 光強度, 光色, 環境光係数};

#[test]
fn 光の色は非有限の成分を拒む() {
    assert!(matches!(光色::try_new(f32::NAN, 1.0, 1.0), Err(ライティング入力Error::色不正)));
}
#[test]
fn 光の強度は負の値を拒む() {
    assert!(matches!(光強度::try_new(-0.1), Err(ライティング入力Error::強度不正)));
}
#[test]
fn 環境光係数は1より大きい値を拒む() {
    assert!(matches!(環境光係数::try_new(1.1), Err(ライティング入力Error::環境光係数不正)));
}
