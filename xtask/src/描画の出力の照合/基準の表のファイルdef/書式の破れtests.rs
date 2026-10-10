use super::super::基準のラベルdef::基準のラベル;
use super::super::照合errordef::描画の出力の照合Error;
use super::super::照合の置き場def::照合の置き場;
use super::基準の表のファイル;
use crate::試験の一時ディレクトリdef::試験の一時ディレクトリ;
use std::error::Error;

fn check破れ(本文: &str, 期待する行番号: usize) -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::try_new()?;
    let 置き場 = 照合の置き場::fromディレクトリ(一時.ディレクトリ().clone());
    let ラベル = 基準のラベル::try_new("broken")?;
    let パス = 置き場.基準の表のパス(&ラベル);
    パス.try_一時ファイル経由で書き込む(本文.as_bytes())?;
    let 表 = 基準の表のファイル::ラベルから指す(&置き場, &ラベル);
    assert!(matches!(表.try_読む(), Err(描画の出力の照合Error::表の書式が違う { パス: 実際のパス, 行番号 }) if 実際のパス == パス && 行番号 == 期待する行番号));
    Ok(())
}

#[test]
fn 未知の入口を行番号付きの破れにする() -> Result<(), Box<dyn Error>> {
    check破れ("render-digest-table 1\n入口 unknown\n報告 成功\n", 2)
}

#[test]
fn 二重の入口を行番号付きの破れにする() -> Result<(), Box<dyn Error>> {
    check破れ("render-digest-table 1\n入口 smoke\n報告 成功\n入口 smoke\n報告 成功\n", 4)
}

#[test]
fn 二重のファイルを行番号付きの破れにする() -> Result<(), Box<dyn Error>> {
    check破れ("render-digest-table 1\n入口 smoke\nファイル 0000000000000001 a.raw\nファイル 0000000000000002 a.raw\n", 4)
}

#[test]
fn どの形にも当たらない行を破れにする() -> Result<(), Box<dyn Error>> {
    check破れ("render-digest-table 1\n入口 smoke\n知らない行\n", 3)
}

#[test]
fn 項目の無い区画を破れにする() -> Result<(), Box<dyn Error>> {
    check破れ("render-digest-table 1\n入口 smoke\n", 2)
}

#[test]
fn 二重の報告を破れにする() -> Result<(), Box<dyn Error>> {
    check破れ("render-digest-table 1\n入口 smoke\n報告 成功\n報告 成功\n", 4)
}

#[test]
fn 書式の宣言が無い表を破れにする() -> Result<(), Box<dyn Error>> {
    check破れ("入口 smoke\n報告 成功\n", 1)
}
