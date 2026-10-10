//! 3つの解像度と粗さの値オブジェクトの値域と導出を確かめる。担うのは、値域の外を拒むことと、
//! 段から一辺と粗さを導く対応が選択どおりであることの2つである。

use crate::distant_environment::derived::{反射率積分表の解像度, 拡散照度の解像度, 立方体画像の一辺, 粗さ, 鏡面畳込みの解像度};

#[test]
fn 一辺は2未満を拒む() {
    assert!(立方体画像の一辺::try_new(1).is_err());
    assert!(立方体画像の一辺::try_new(2).is_ok());
}

#[test]
fn 既定の鏡面畳込みは128の6段である() {
    let 解像度 = 鏡面畳込みの解像度::default();
    let 一辺一覧: Vec<u32> = 解像度.全段().into_iter().map(|段| 解像度.段の一辺(段).値()).collect();
    assert_eq!(一辺一覧, vec![128, 64, 32, 16, 8, 4]);
    let 粗さ一覧: Vec<f32> = 解像度.全段().into_iter().map(|段| 解像度.段の粗さ(段).値()).collect();
    assert_eq!(粗さ一覧, vec![0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
}

#[test]
fn 最も粗い段が2テクセル未満になる段数を拒む() {
    assert!(鏡面畳込みの解像度::try_new(8, 4).is_err());
    assert!(鏡面畳込みの解像度::try_new(8, 3).is_ok());
}

#[test]
fn 既定の拡散照度は32である() {
    assert_eq!(拡散照度の解像度::default().面の一辺().値(), 32);
    assert_eq!(拡散照度の解像度::default().面の一辺().全テクセル数(), 32 * 32 * 6);
}

#[test]
fn 既定の反射率積分表は256の正方である() {
    let 解像度 = 反射率積分表の解像度::default();
    assert_eq!((解像度.横(), 解像度.縦()), (256, 256));
    assert_eq!(解像度.全テクセル数(), 256 * 256);
}

#[test]
fn 粗さは値域の外を拒み二乗を広がりに返す() {
    assert!(粗さ::try_new(-0.1).is_err());
    assert!(粗さ::try_new(1.1).is_err());
    assert!(粗さ::try_new(f32::NAN).is_err());
    assert!((粗さ::try_new(0.5).unwrap().分布の広がり() - 0.25).abs() < 1.0e-12);
}
