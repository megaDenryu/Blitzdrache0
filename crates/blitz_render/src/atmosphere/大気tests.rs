//! 大気数学の検証の共通の器。検査そのものは子モジュールが持ち、ここには全検査が使う地球標準の媒体の組み立てだけを置く。
//!
//! この媒体は参照一致検査の条件でもあり、同じ値が`crates/blitz_render/data/bruneton_reference.txt`の
//! パラメータ行にも記録されている。両者が一致することは参照一致検査そのものが確かめる。

#![allow(clippy::unwrap_used)]

#[path = "大気tests/空中遠近ボリュームtests.rs"]
mod 空中遠近ボリュームtests;
#[path = "大気tests/空中遠近ボリュームの写像tests.rs"]
mod 空中遠近ボリュームの写像tests;
#[path = "大気tests/密度分布tests.rs"]
mod 密度分布tests;
#[path = "大気tests/交差tests.rs"]
mod 交差tests;
#[path = "大気tests/多重散乱のベイク済み画像tests.rs"]
mod 多重散乱のベイク済み画像tests;
#[path = "大気tests/多重散乱のベイク済み画像の写像tests.rs"]
mod 多重散乱のベイク済み画像の写像tests;
#[path = "大気tests/多重散乱の等比級数tests.rs"]
mod 多重散乱の等比級数tests;
#[path = "大気tests/光学距離tests.rs"]
mod 光学距離tests;
#[path = "大気tests/位相関数tests.rs"]
mod 位相関数tests;
#[path = "大気tests/参照データの解析.rs"]
mod 参照データの解析;
#[path = "大気tests/reference_record.rs"]
mod reference_record;
#[path = "大気tests/参照との一致tests.rs"]
mod 参照との一致tests;
#[path = "大気tests/skyview_lookup_tests.rs"]
mod skyview_lookup_tests;
#[path = "大気tests/skyview_lut_tests.rs"]
mod skyview_lut_tests;
#[path = "大気tests/skyview_mapping_tests.rs"]
mod skyview_mapping_tests;
#[path = "大気tests/太陽円盤tests.rs"]
mod 太陽円盤tests;
#[path = "大気tests/太陽相対フレームtests.rs"]
mod 太陽相対フレームtests;
#[path = "大気tests/太陽の遮蔽判定tests.rs"]
mod 太陽の遮蔽判定tests;
#[path = "大気tests/透過率のベイク済み画像tests.rs"]
mod 透過率のベイク済み画像tests;
#[path = "大気tests/透過率tests.rs"]
mod 透過率tests;

use blitz_math::メートル;

use super::{密度分布, 消散係数RGB, 消散媒体, 減衰成分};

pub(super) const 下端半径: f32 = 6_360_000.0;
pub(super) const 上端半径: f32 = 6_460_000.0;
pub(super) const レイリー散乱係数: [f32; 3] = [5.802e-6, 13.558e-6, 33.100e-6];
pub(super) const レイリー尺度高度: f32 = 8000.0;
/// ミーの散乱係数。7aが焼いた物理量はミーの消散係数だけで決まるためこの値は計算へ入らないが、参照の大気は
/// 採用した物理定数と同じ媒体で組まなければ後段の多重散乱で条件が食い違うため、焼いた条件との一致検査がこの値も見る。
/// 値は`blitz_engine`のミー成分の地球標準の散乱係数と同じである。
pub(super) const ミー散乱係数: f32 = 3.996e-6;
/// ミーの消散係数。散乱3.996e-6と吸収0.444e-6の和であり、透過率と光学距離を決めるのはこちらである。
pub(super) const ミー消散係数: f32 = 4.440e-6;
pub(super) const ミー尺度高度: f32 = 1200.0;
pub(super) const 吸収消散係数: [f32; 3] = [0.650e-6, 1.881e-6, 0.085e-6];
pub(super) const 吸収下端高度: f32 = 10_000.0;
pub(super) const 吸収頂点高度: f32 = 25_000.0;
pub(super) const 吸収上端高度: f32 = 40_000.0;
pub(super) const 位相非対称係数: f32 = 0.8;

fn メートルに包む(値: f32) -> メートル {
    メートル::new(値)
}

pub(super) fn 地球標準の媒体() -> 消散媒体 {
    let [赤, 緑, 青] = レイリー散乱係数;
    let レイリー = 減衰成分::new(消散係数RGB::try_毎メートルから(赤, 緑, 青).unwrap(), 密度分布::try_指数分布(メートルに包む(レイリー尺度高度)).unwrap());
    let ミー = 減衰成分::new(消散係数RGB::try_毎メートルから(ミー消散係数, ミー消散係数, ミー消散係数).unwrap(), 密度分布::try_指数分布(メートルに包む(ミー尺度高度)).unwrap());
    let [吸収赤, 吸収緑, 吸収青] = 吸収消散係数;
    let 吸収 = 減衰成分::new(
        消散係数RGB::try_毎メートルから(吸収赤, 吸収緑, 吸収青).unwrap(),
        密度分布::try_テント(メートルに包む(吸収下端高度), メートルに包む(吸収頂点高度), メートルに包む(吸収上端高度)).unwrap(),
    );
    消散媒体::try_new(メートルに包む(下端半径), メートルに包む(上端半径), レイリー, ミー, 吸収).unwrap()
}
