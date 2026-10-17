//! 画面に出す名前とTransformの値の試験。名前の検査、Transformの欄の並びと欄の変更の当て方、チャンクの北西の角の大域ワールド位置を確かめる。
#![allow(clippy::unwrap_used)]

use blitz_editor_core::{欄の値, 欄の変更, 欄の数};
use blitz_math::{メートル, ラジアン, 大域メートル, 大域ワールド位置};

use crate::{
    チャンク座標, 三次元の回転, 大きさを持たない, 座標軸, 画面に出す名前, 縦の軸まわりの回転, 軸ごとの大きさ, 配置情報のTransform, 配置情報の値の生成Error, 配置情報の既定の欄, 配置情報の欄の適用Error
};

// 東・上・南の順の成分から作る大域ワールド位置。
fn 位置(成分: [f64; 3]) -> 大域ワールド位置 {
    let [x, y, z] = 成分.map(大域メートル::new);
    大域ワールド位置::new(x, y, z)
}

fn 建物と同じ形のtransform() -> 配置情報のTransform<縦の軸まわりの回転, 大きさを持たない> {
    配置情報のTransform::new(位置([1.0, 2.0, 3.0]), 縦の軸まわりの回転::default(), 大きさを持たない)
}

#[test]
fn 画面に出す名前は空と64文字を超える名前と制御文字を拒む() {
    assert_eq!(画面に出す名前::try_new(String::new()), Err(配置情報の値の生成Error::名前が空));
    assert_eq!(画面に出す名前::try_new("あ".repeat(65)), Err(配置情報の値の生成Error::名前が長すぎる { 文字数: 65 }));
    assert_eq!(画面に出す名前::try_new("岩\n1".to_owned()), Err(配置情報の値の生成Error::名前が制御文字を含む));
    assert_eq!(画面に出す名前::try_new("あ".repeat(64)).unwrap().表記().chars().count(), 64);
    assert_eq!(画面に出す名前::try_new("キツネ 1".to_owned()).unwrap().表記(), "キツネ 1");
}

#[test]
fn transformの欄は位置の3つの後に回転と大きさの型が決める欄を並べる() {
    assert_eq!(建物と同じ形のtransform().欄の並び().len(), 4);
    let 動物と同じ形 = 配置情報のTransform::new(位置([0.0, 0.0, 0.0]), 三次元の回転::default(), 軸ごとの大きさ::default());
    let 識別子の並び: Vec<_> = 動物と同じ形.欄の並び().iter().map(|欄| *欄.識別子()).collect();
    let 軸の欄の作り方: [fn(座標軸) -> 配置情報の既定の欄; 3] = [配置情報の既定の欄::位置, 配置情報の既定の欄::回転, 配置情報の既定の欄::大きさ];
    let 期待: Vec<_> = 軸の欄の作り方.into_iter().flat_map(|作り方| 座標軸::全部.map(作り方)).collect();
    assert_eq!(識別子の並び, 期待);
}

#[test]
fn transformは位置と回転の欄の変更を当て持たない欄と違う種類の値を拒む() {
    let transform = 建物と同じ形のtransform();
    let 東へ = 欄の変更::new(配置情報の既定の欄::位置(座標軸::X), 欄の値::メートル(欄の数::new(10.0)));
    assert_eq!(transform.try_apply欄の変更(&東へ).unwrap().位置(), 位置([10.0, 2.0, 3.0]));
    let 回す = 欄の変更::new(配置情報の既定の欄::回転(座標軸::Y), 欄の値::度(欄の数::new(90.0)));
    let 回した角度 = transform.try_apply欄の変更(&回す).unwrap().回転().角度();
    assert!((回した角度.値() - ラジアン::度から(90.0).値()).abs() < 1.0e-6);
    let 持たない欄 = [配置情報の既定の欄::回転(座標軸::X), 配置情報の既定の欄::大きさ(座標軸::X), 配置情報の既定の欄::名前];
    for 欄 in 持たない欄 {
        let 変更 = 欄の変更::new(欄, 欄の値::度(欄の数::new(1.0)));
        assert_eq!(transform.try_apply欄の変更(&変更), Err(配置情報の欄の適用Error::欄を持たない), "{欄:?}");
    }
    let 文字列の位置 = 欄の変更::new(配置情報の既定の欄::位置(座標軸::Y), 欄の値::文字列("1".to_owned()));
    assert_eq!(transform.try_apply欄の変更(&文字列の位置), Err(配置情報の欄の適用Error::欄の値の種類が違う));
    let 有限でない位置 = 欄の変更::new(配置情報の既定の欄::位置(座標軸::Z), 欄の値::メートル(欄の数::new(f64::NAN)));
    assert_eq!(transform.try_apply欄の変更(&有限でない位置), Err(配置情報の値の生成Error::位置が有限でない.into()));
}

#[test]
fn チャンクの北西の角は東西の番号を東へ南北の番号を南へ一辺ずつ並べた位置である() {
    let 座標 = チャンク座標::原点().with東西の番号(2).with南北の番号(-1);
    assert_eq!(座標.calc北西の角の大域ワールド位置(メートル::new(256.0)), 位置([512.0, 0.0, -256.0]));
}
