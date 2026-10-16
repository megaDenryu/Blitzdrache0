//! 起動の指定の試験。起動の引数の語の並びから、編集する起動・画面の確かめの起動(置き場と描く回数)・地形の焼き直しの計測の起動(丘を置く場所と描く回数)を読み、読めない並びを理由を付けて拒むことを確かめる。
#![allow(clippy::unwrap_used)]

use super::{既定の描く回数, 起動の指定, 起動の指定の読み込みError, 通しの確かめ置き場};
use crate::シーンビュー4つのgpu時間の計測def::{シーンビュー4つのGPU時間の計測の計画, 計測の置き場};
use crate::地形の焼き直しの計測def::丘を置く場所;

fn 読む(語の列: &[&str]) -> Result<起動の指定, 起動の指定の読み込みError> {
    起動の指定::try_from起動の引数(語の列.iter().map(|語| (*語).to_string()))
}

#[test]
fn 引数が無ければ編集し画面の確かめは置き場と回数か既定の回数を読む() {
    assert_eq!(読む(&[]).unwrap(), 起動の指定::編集する);
    let 起動の指定::画面を確かめる(計画, 置き場) = 読む(&["--screen-check", "置き場", "931"]).unwrap() else {
        panic!("画面の確かめの起動として読まなかった");
    };
    assert_eq!((計画.描く回数().数(), 計画.カメラを倒す描画の番号()), (931, 300), "シーンビュー4つの確かめの描画を除いた900回の3分の1でカメラを倒さなかった");
    assert_eq!(置き場, 通しの確かめ置き場::from起動の引数("置き場".to_string()).unwrap());
    let 起動の指定::画面を確かめる(既定の計画, _) = 読む(&["--screen-check", "置き場"]).unwrap() else {
        panic!("回数の無い画面の確かめの語を画面の確かめの起動として読まなかった");
    };
    assert_eq!(既定の計画.描く回数(), 既定の描く回数);
    assert_eq!(既定の計画.カメラを倒す描画の番号(), 400, "シーンビュー4つの確かめの描画を足してカメラを倒す描画が動いた");
    let 起動の指定::地形の焼き直しを計測する(計測) = 読む(&["--terrain-rebake"]).unwrap() else {
        panic!("地形の焼き直しの計測の語を計測の起動として読まなかった");
    };
    assert_eq!((計測.描く回数().数(), 計測.丘の場所()), (600, 丘を置く場所::原点のチャンクの中心));
    let 起動の指定::地形の焼き直しを計測する(角の計測) = 読む(&["--terrain-rebake", "--chunk-corner", "900"]).unwrap() else {
        panic!("4つのチャンクの角の語を付けた計測の語を計測の起動として読まなかった");
    };
    assert_eq!((角の計測.描く回数().数(), 角の計測.丘の場所()), (900, 丘を置く場所::四つのチャンクの角));
}

#[test]
fn 読めない引数は理由を付けて拒む() {
    assert!(matches!(読む(&["--edit"]), Err(起動の指定の読み込みError::知らない引数(_))));
    assert!(matches!(読む(&["--screen-check"]), Err(起動の指定の読み込みError::通しの確かめ置き場が無い)));
    assert!(matches!(読む(&["--screen-check", ""]), Err(起動の指定の読み込みError::通しの確かめ置き場が無い)));
    assert!(matches!(読む(&["--screen-check", "置き場", "多い"]), Err(起動の指定の読み込みError::描く回数を読めない(_))));
    assert!(matches!(読む(&["--screen-check", "置き場", "3"]), Err(起動の指定の読み込みError::描く回数が少ない(_))));
    assert!(matches!(読む(&["--screen-check", "置き場", "900", "余り"]), Err(起動の指定の読み込みError::知らない引数(_))));
    assert!(matches!(読む(&["--terrain-rebake", "900", "余り"]), Err(起動の指定の読み込みError::知らない引数(_))));
    assert!(matches!(読む(&["--terrain-rebake", "900", "--chunk-corner"]), Err(起動の指定の読み込みError::知らない引数(_))));
}

#[test]
fn シーンビュー4つのgpu時間の計測の語は計測の置き場を取り余りを拒む() {
    assert_eq!(
        読む(&["--four-views-gpu-time", "置き場"]).unwrap(),
        起動の指定::シーンビュー4つのGPU時間を計測する(シーンビュー4つのGPU時間の計測の計画::default(), 計測の置き場::from起動の引数("置き場".to_string()).unwrap())
    );
    assert!(matches!(読む(&["--four-views-gpu-time", "置き場", "900"]), Err(起動の指定の読み込みError::知らない引数(_))));
}

#[test]
fn シーンビュー4つのgpu時間の計測の語は置き場が無いか空なら拒む() {
    assert!(matches!(読む(&["--four-views-gpu-time"]), Err(起動の指定の読み込みError::計測の置き場が無い)));
    assert!(matches!(読む(&["--four-views-gpu-time", ""]), Err(起動の指定の読み込みError::計測の置き場が無い)));
}
