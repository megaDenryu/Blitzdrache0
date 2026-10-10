use std::collections::BTreeMap;
use std::error::Error;

use super::super::入口の出力の定義::入口の出力;
use super::super::出力の相対パスの定義::出力の相対パス;
use super::super::基準のラベルの定義::基準のラベル;
use super::super::基準の表の定義::基準Map;
use super::super::報告の項目の定義::報告の項目;
use super::super::検収の入口の定義::検収の入口;
use super::super::照合の置き場の定義::照合の置き場;
use super::基準の表のファイル;
use crate::試験の一時ディレクトリの定義::試験の一時ディレクトリ;
use blitz_asset_compiler::内容ハッシュ;
use blitz_file::{ディレクトリ名, 相対ディレクトリパス, 相対ファイルパス};

#[test]
fn 基準の表を書いて読むと全ての入口とファイルと報告が戻る() -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::try_new()?;
    let 置き場 = 照合の置き場::fromディレクトリ(一時.ディレクトリ().相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(ディレクトリ名::new("tables"))));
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
