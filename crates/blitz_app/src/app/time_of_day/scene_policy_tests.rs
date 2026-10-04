//! 起動引数から決まる見え方の方式の組の検査。世界の種別ごとに名前の付いた既定値が選ばれることと、空の2つの上書きが
//! 別の効き方をすることを固定する。照明の供給元とフレームの組み立ての上書きの固定は`supply_tests`が持つ。
//!
//! 組そのものは世界の種別と起動設定だけを見るが、検査は起動引数の文字列から通す。引数の解き方と既定値の選び方が別々に壊れたときに、
//! どちらが壊れたのかをこの検査だけで言えるようにするためである。

#![allow(clippy::unwrap_used)]

mod supply_tests;

use blitz_engine::auto_exposure::露出方式;
use blitz_engine::sky::世界の空の宣言;

use super::scene_policy;
use crate::app::見え方の描画入力の組み立て::見え方の方式の組;
use crate::cli::{引数を解析する, 起動要求};
use crate::error::起動エラー;

pub(super) fn 起動引数から見え方を決める(引数: &[&str]) -> Result<見え方の方式の組, 起動エラー> {
    let 引数一覧: Vec<String> = 引数.iter().map(|語| (*語).to_string()).collect();
    let 起動要求::描画実行(設定) = 引数を解析する(&引数一覧).unwrap() else {
        panic!("{引数:?}が描画実行の要求にならなかった");
    };
    scene_policy::見え方の方式の組を決める(&設定)
}

fn 世界の見え方(シーン名: &str) -> 見え方の方式の組 {
    起動引数から見え方を決める(&["--scene", シーン名]).unwrap()
}

fn 空ありか(宣言: 世界の空の宣言) -> bool {
    matches!(宣言, 世界の空の宣言::空あり { .. })
}

#[test]
fn 世界の種別ごとに名前の付いた既定値を選ぶ() {
    for シーン名 in ["terrain_origin", "terrain_visual", "terrain_night_lights"] {
        assert_eq!(世界の見え方(シーン名), 見え方の方式の組::地形の世界(), "{シーン名}");
    }
    for シーン名 in ["terrain_fox_tour", "terrain_editor_world"] {
        assert_eq!(世界の見え方(シーン名), 見え方の方式の組::時間再構成を使わない地形の世界(), "{シーン名}");
    }
    assert_eq!(世界の見え方("indirect_probe"), 見え方の方式の組::間接照明の検収世界());
    for シーン名 in ["quad", "helmet", "shadow_scene", "fox", "vegetation_cull", "instance_all_culled", "material_reload", "prop_village"] {
        assert_eq!(世界の見え方(シーン名), 見え方の方式の組::空の無い世界(), "{シーン名}");
    }
}

#[test]
fn 地形世界と間接照明の検収世界だけが空を持ち検証世界は持たない() {
    for シーン名 in ["terrain_origin", "indirect_probe"] {
        let 方式 = 世界の見え方(シーン名).空と照明と露出();
        assert!(空ありか(方式.空の宣言()) && 方式.空を描くか(), "{シーン名}");
    }
    for シーン名 in ["quad", "helmet", "shadow_scene", "fox", "vegetation_cull"] {
        let 方式 = 世界の見え方(シーン名).空と照明と露出();
        assert!(!空ありか(方式.空の宣言()) && !方式.空を描くか(), "{シーン名}");
    }
}

#[test]
fn 空ありとして扱う指定は空の宣言そのものを上書きし間接照明と露出は動かさない() {
    let 方式 = 起動引数から見え方を決める(&["--scene", "quad", "--sky"]).unwrap().空と照明と露出();
    let 既定 = 見え方の方式の組::空の無い世界().空と照明と露出();
    assert!(空ありか(方式.空の宣言()) && 方式.空を描くか());
    assert_eq!((方式.間接照明の方式(), 方式.露出方式()), (既定.間接照明の方式(), 既定.露出方式()));
}

#[test]
fn 空を描かない指定は空の宣言を残したまま空パスだけを外す() {
    let 方式 = 起動引数から見え方を決める(&["--scene", "terrain_origin", "--no-sky"]).unwrap().空と照明と露出();
    let 既定 = 見え方の方式の組::地形の世界().空と照明と露出();
    assert!(!方式.空を描くか());
    assert_eq!((方式.空の宣言(), 方式.間接照明の方式(), 方式.露出方式()), (既定.空の宣言(), 既定.間接照明の方式(), 既定.露出方式()));
}

#[test]
fn 時刻別固定で描く指定は地形世界の露出だけを落とす() {
    let 方式 = 起動引数から見え方を決める(&["--scene", "terrain_origin", "--no-auto-exposure"]).unwrap().空と照明と露出();
    let 既定 = 見え方の方式の組::地形の世界().空と照明と露出();
    assert_eq!(方式.露出方式(), 露出方式::時刻別固定);
    assert_eq!((方式.空の宣言(), 方式.空を描くか(), 方式.間接照明の方式()), (既定.空の宣言(), 既定.空を描くか(), 既定.間接照明の方式()));
}
