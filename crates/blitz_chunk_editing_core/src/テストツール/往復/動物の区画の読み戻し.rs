//! @contract 動物の区画を持つファイルを保存して読み戻すと同じ値になり、正しい区画の値は書かれた順に読める。
#![allow(clippy::unwrap_used)]

use blitz_design::MEntity;
use blitz_editor_core::保存できるファイル;
use blitz_math::{大域メートル, 大域ワールド位置};

use super::super::世界のファイルtest準備::applyコマンド;
use super::動物の区画test準備::{動物1匹の区画の内容, 動物の区画の内容を作る, 動物の区画を足して読む, 平らなファイル};
use crate::{三次元の回転, 世界のファイル, 動物Command, 動物定義, 動物定義の識別子, 画面に出す名前, 軸ごとの大きさ, 配置情報のTransform};

fn 位置(東: f64, 上: f64, 南: f64) -> 大域ワールド位置 {
    大域ワールド位置::new(大域メートル::new(東), 大域メートル::new(上), 大域メートル::new(南))
}

#[test]
fn 動物の区画を持つファイルを保存して読み戻すと同じ値になる() {
    let 置く = |ファイル: 世界のファイル, 東: f64, 南: f64| {
        let 配置 = ファイル.動物().try_calc置く動物の配置(&動物定義::置ける動物の一覧()[0], 位置(東, 0.0, 南)).unwrap();
        applyコマンド(ファイル, 動物Command::置く { 配置 })
    };
    let ファイル = 置く(置く(平らなファイル(), 10.0, 20.0), 150.0, 180.0);
    // @explain @contract 縦の軸のまわりに180度回した回転。成分の長さがちょうど1であり、読むときの長さの揃え直しで値が変わらない。
    let 回転 = 三次元の回転::try_from_xyzw配列([0.0, 1.0, 0.0, 0.0]).unwrap();
    let 大きさ = 軸ごとの大きさ::try_from倍率の配列([1.5, 0.5, 2.0]).unwrap();
    let 識別子 = ファイル.動物().配置list()[0].識別子().clone();
    let ファイル = applyコマンド(
        ファイル,
        動物Command::Transformを置き換える {
            識別子: 識別子.clone(),
            transform: 配置情報のTransform::new(位置(12.5, 3.25, 40.0), 回転, 大きさ),
        },
    );
    let 名前 = 画面に出す名前::try_new("森のキツネ".to_owned()).unwrap();
    let ファイル = applyコマンド(ファイル, 動物Command::名前を置き換える { 識別子, 名前 });
    assert_eq!(世界のファイル::try_from保存の内容(&ファイル.to保存の内容()).unwrap(), ファイル);
}

#[test]
fn 正しい動物の区画は位置のxとyとzと回転と大きさと名前を順に読む() {
    let 一匹目 = 動物1匹の区画の内容::default().with位置([12.5, 3.25, 40.0]).with回転([0.0, 1.0, 0.0, 0.0]).with倍率([1.5, 0.5, 2.0]).with名前("森のキツネ");
    let 二匹目 = 動物1匹の区画の内容::default().with識別子("fox_7");
    let ファイル = 動物の区画を足して読む(&[&動物の区画の内容を作る(&[一匹目, 二匹目])]).unwrap();
    let 配置list = ファイル.動物().配置list();
    assert_eq!(配置list.iter().map(|配置| 配置.識別子().表記()).collect::<Vec<_>>(), ["fox_1", "fox_7"]);
    let transform = 配置list[0].transform();
    assert_eq!([transform.位置().x().値(), transform.位置().y().値(), transform.位置().z().値()], [12.5, 3.25, 40.0]);
    assert_eq!(transform.回転().to_xyzw配列(), [0.0, 1.0, 0.0, 0.0]);
    assert_eq!(transform.大きさ().to倍率の配列(), [1.5, 0.5, 2.0]);
    assert_eq!(配置list[0].画面に出す名前().表記(), "森のキツネ");
    assert_eq!(配置list[0].定義の識別子(), 動物定義の識別子::キツネ);
}
