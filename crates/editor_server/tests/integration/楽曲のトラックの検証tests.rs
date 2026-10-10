//! 楽曲の検証のうち、トラック1本に掛かる項目(音の並びと楽器の音の種類の一致・種類と音の並びの一致・音高の範囲・音量)を確かめる。
#![allow(clippy::unwrap_used)]
#![allow(non_snake_case)]

use editor_server::{トラックKind, 打楽器Kind, 楽器, 音の並び};

#[test]
fn 音の並びと音の種類が一致する楽器なら種類を問わず通る() {
    for (種類, 楽器) in [(トラックKind::旋律, 楽器::フルート), (トラックKind::伴奏, 楽器::弦楽合奏), (トラックKind::低音, 楽器::グランドピアノ)] {
        let mut 対象 = crate::common::楽曲の例();
        対象.トラック構成[0].種類 = 種類;
        対象.トラック構成[0].楽器 = 楽器;
        対象.check().unwrap();
    }
}

#[test]
fn 打楽器の行を持つトラックへ音高の楽器を割り当てると拒む() {
    let mut 対象 = crate::common::楽曲の例();
    対象.トラック構成[1].楽器 = 楽器::グランドピアノ;
    assert!(対象.check().is_err());
}

#[test]
fn 音高の行を持つトラックへ打楽器の楽器を割り当てると拒む() {
    let mut 対象 = crate::common::楽曲の例();
    対象.トラック構成[0].楽器 = 楽器::生ドラム;
    assert!(対象.check().is_err());
}

#[test]
fn 打楽器のトラックの音の並びが音高の行一覧なら拒む() {
    let mut 対象 = crate::common::楽曲の例();
    対象.トラック構成[1].音の並び = 音の並び::音高の行一覧(vec![36, 38]);
    assert!(対象.check().is_err());
}

#[test]
fn 旋律のトラックの音の並びが打楽器の行一覧なら拒む() {
    let mut 対象 = crate::common::楽曲の例();
    対象.トラック構成[0].音の並び = 音の並び::打楽器の行一覧(vec![打楽器Kind::ハイハット]);
    assert!(対象.check().is_err());
}

#[test]
fn 音高番号は127まで受け入れ128を拒む() {
    let mut 通る = crate::common::楽曲の例();
    通る.トラック構成[0].音の並び = 音の並び::音高の行一覧(vec![0, 127, 60]);
    通る.check().unwrap();

    let mut 拒む = crate::common::楽曲の例();
    拒む.トラック構成[0].音の並び = 音の並び::音高の行一覧(vec![0, 128, 60]);
    assert!(拒む.check().is_err());
}

#[test]
fn トラックの音量は0から1だけを受け入れる() {
    let mut 通る = crate::common::楽曲の例();
    通る.トラック構成[0].音量 = 1.0;
    通る.check().unwrap();

    let mut 拒む = crate::common::楽曲の例();
    拒む.トラック構成[0].音量 = 1.000_1;
    assert!(拒む.check().is_err());
}

#[test]
fn トラックの表示名が空白だけなら拒む() {
    let mut 対象 = crate::common::楽曲の例();
    対象.トラック構成[0].表示名 = "   ".to_string();
    assert!(対象.check().is_err());
}

#[test]
fn 音の並びは1行以上を求め0行を拒む() {
    let mut 通る = crate::common::楽曲の例();
    通る.トラック構成[1].音の並び = 音の並び::打楽器の行一覧(vec![打楽器Kind::ハイハット]);
    通る.パターン一覧[0].格子[1] = crate::common::打点のない格子(1);
    通る.check().unwrap();

    let mut 拒む = crate::common::楽曲の例();
    拒む.トラック構成[1].音の並び = 音の並び::打楽器の行一覧(Vec::new());
    拒む.パターン一覧[0].格子[1] = crate::common::打点のない格子(0);
    assert!(拒む.check().is_err());
}
