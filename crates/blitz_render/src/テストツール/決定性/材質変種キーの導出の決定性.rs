//! 材質の3軸から変種キーを導出すると、同じ入力からは常に同じキーが出ることの回帰テスト。
//! 参照: `crate::vulkan::材質変種`

#![allow(clippy::unwrap_used)]

use super::super::契約::材質変種test準備::標準金属粗さpbrの有無;
use crate::vulkan::材質変種::表面描画状態def::表面描画状態;
use crate::vulkan::材質変種::{シェーディングモデル種別, 材質の3軸};
use crate::vulkan::材質資源表::材質特徴集合;

#[test]
fn 同じ3軸からは常に同じキーが出る() {
    let 特徴集合 = 材質特徴集合::役割ごとの有無から導出する(標準金属粗さpbrの有無(0b101));
    let 三軸 = 材質の3軸::new(シェーディングモデル種別::標準金属粗さPBR, 特徴集合, 表面描画状態::不透明両面());
    assert_eq!(三軸.try_変種キーへ正規化する().unwrap(), 三軸.try_変種キーへ正規化する().unwrap());
}
