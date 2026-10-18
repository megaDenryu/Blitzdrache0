//! 描画の出力の照合の基準の表が、書いて読み戻すと同じ値に戻り、書式の破れを行番号つきで返すことを守る。後の区画や行が前を黙って上書きすると、基準の表が実際の出力と食い違ったまま照合が通る。
//! 参照: `xtask/src/描画の出力の照合.rs` の冒頭の説明

use std::collections::BTreeMap;
use std::error::Error;

use blitz_asset_compiler::内容ハッシュ;
use blitz_file::{ディレクトリ名, 相対ディレクトリパス, 相対ファイルパス};

use crate::描画の出力の照合::入口の出力def::入口の出力;
use crate::描画の出力の照合::出力の相対パスdef::出力の相対パス;
use crate::描画の出力の照合::基準のラベルdef::基準のラベル;
use crate::描画の出力の照合::基準の表def::基準Map;
use crate::描画の出力の照合::基準の表のファイルdef::基準の表のファイル;
use crate::描画の出力の照合::報告の項目def::報告の項目;
use crate::描画の出力の照合::検収の入口def::検収の入口;
use crate::描画の出力の照合::照合errordef::描画の出力の照合Error;
use crate::描画の出力の照合::照合置き場def::照合置き場;
use crate::試験の一時ディレクトリdef::試験の一時ディレクトリ;

fn check破れ(本文: &str, 期待する行番号: usize) -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::try_new()?;
    let 置き場 = 照合置き場::fromディレクトリ(一時.ディレクトリ().clone());
    let ラベル = 基準のラベル::try_new("broken")?;
    let パス = 置き場.基準の表のパス(&ラベル);
    パス.try_一時ファイル経由で書き込む(本文.as_bytes())?;
    let 表 = 基準の表のファイル::ラベルから指す(&置き場, &ラベル);
    assert!(matches!(表.try_読む(), Err(描画の出力の照合Error::表の書式が違う { パス: 実際のパス, 行番号 }) if 実際のパス == パス && 行番号 == 期待する行番号));
    Ok(())
}

#[test]
fn 基準の表に同じ入口の区画が2つあるときは後の区画が前を上書きせず行番号つきの書式の破れとして返す() -> Result<(), Box<dyn Error>> {
    check破れ("render-digest-table 1\n入口 smoke\n報告 成功\n入口 smoke\n報告 成功\n", 4)
}

#[test]
fn 基準の表の1つの入口に同じファイルの行が2つあるときは後の行が前を上書きせず行番号つきの書式の破れとして返す() -> Result<(), Box<dyn Error>> {
    check破れ("render-digest-table 1\n入口 smoke\nファイル 0000000000000001 a.raw\nファイル 0000000000000002 a.raw\n", 4)
}

#[test]
fn 基準の表に項目が1つも無い入口の区画があるときは空の基準として通さず行番号つきの書式の破れとして返す() -> Result<(), Box<dyn Error>> {
    check破れ("render-digest-table 1\n入口 smoke\n", 2)
}

#[test]
fn 基準の表の先頭に書式の宣言が無いときは読み始めず1行目の書式の破れとして返す() -> Result<(), Box<dyn Error>> {
    check破れ("入口 smoke\n報告 成功\n", 1)
}

#[test]
fn 基準の表を書いて読み戻すと全ての入口のファイルと報告の項目が同じ値で戻り表のパスは置き場の下のラベル名のファイルになる() -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::try_new()?;
    let 置き場 = 照合置き場::fromディレクトリ(一時.ディレクトリ().相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(ディレクトリ名::new("tables"))));
    let ラベル = 基準のラベル::try_new("before")?;
    let ファイル = 基準の表のファイル::ラベルから指す(&置き場, &ラベル);
    let mut 入口ごとの出力 = BTreeMap::new();
    for 入口 in 検収の入口::全部 {
        let 相対パス = 出力の相対パス::from表の文字列("絵の値/a.raw").ok_or("相対パスを作れない")?;
        let ファイルの表 = BTreeMap::from([(相対パス, 内容ハッシュ::fromバイト列(b"pixels"))]);
        let 報告 = 報告の項目::出力の文字列から抜き出す("[xtask] パス4本、違反0件");
        入口ごとの出力.insert(入口, 入口の出力::new(ファイルの表, 報告));
    }
    let 表 = 基準Map::new(入口ごとの出力);
    ファイル.try_書く(&表)?;
    assert_eq!(ファイル.try_読む()?, 表);
    let 相対 = 相対ファイルパス::calc基準からファイルへの相対(一時.ディレクトリ(), &置き場.基準の表のパス(&ラベル)).map(|相対| 相対.to_string());
    assert_eq!(相対.as_deref(), Some("tables/before.txt"));
    Ok(())
}
