//! @contract @explain 接合点の語彙の仕様。名前・寸法・姿勢・法線方向のずらしの生成が、破れた値を型付きエラーで拒むことを確認する。

#![cfg(test)]
#![allow(clippy::unwrap_used)]

use blitz_math::{メートル, 方向, 部品ローカル};

use crate::{接合点の生成Error, 接合点名, 接合面の姿勢, 接合面の形と寸法, 法線方向のずらし};

fn 方向を作る(x: f32, y: f32, z: f32) -> 方向<部品ローカル> {
    方向::try_new(x, y, z).unwrap()
}

/// @contract @see 空の接合点名は、空白を除いた後でも空であれば生成の時に拒まれる。
/// 参照: `_doc/設計/エンジンのAPI/blitz_assemblyのAPI.md`「1.1 名前と寸法」
#[test]
fn 空の接合点名は生成の時に拒まれる() {
    assert_eq!(接合点名::try_new("   "), Err(接合点の生成Error::名前が空));
}

/// @contract @see 向きと上方向が直交していない接合面の姿勢は生成の時に拒まれる。
/// 参照: `_doc/設計/エンジンのAPI/blitz_assemblyのAPI.md`「1.2 姿勢と接合点」
#[test]
fn 直交していない向きと上方向の接合面の姿勢は拒まれる() {
    let 向き = 方向を作る(0.0, 1.0, 0.0);
    assert!(matches!(接合面の姿勢::try_new(向き, 向き), Err(接合点の生成Error::向きと上方向が直交していない { .. })));
}

/// @contract @see 零・負・非有限の幅を持つ矩形の接合面は、生成の時に拒まれる。
/// 参照: `_doc/設計/エンジンのAPI/blitz_assemblyのAPI.md`「1.1 名前と寸法」
#[test]
fn 零や負や非有限の接合面の寸法は生成の時に拒まれる() {
    for 幅 in [0.0, -1.0, f32::NAN] {
        assert!(接合面の形と寸法::try_from矩形の幅と高さ(メートル::new(1.0) * 幅, メートル::new(1.0)).is_err());
    }
}

/// @contract @see 非有限の法線方向のずらしは、生成の時に型付きエラーで拒まれる。
/// 参照: `_doc/設計/エンジンのAPI/blitz_assemblyのAPI.md`「1.1 名前と寸法」
#[test]
fn 非有限の法線方向のずらしは生成の時に拒まれる() {
    assert!(法線方向のずらし::try_new(メートル::new(1.0) * f32::NAN).is_err());
    assert!(法線方向のずらし::try_new(メートル::new(1.0) * f32::INFINITY).is_err());
}
