//! @explain @see 基準に無い入口を違反にし、入口を起動しないことを確かめる。入口は子プロセスを要するため、起動しないテストの範囲で作る。
//! 参照: `_doc/設計/xtaskの検査器と道具の細かい仕様.md`「4. 検収の道具」

use super::super::入口の実行係def::入口の実行係;
use super::super::基準のラベルdef::基準のラベル;
use super::super::基準の表def::基準Map;
use super::super::基準の表のファイルdef::基準の表のファイル;
use super::super::照合error::描画の出力の照合Error;
use super::super::走査の範囲def::走査の範囲;
use super::描画の出力の照合係;
use crate::テストの一時ディレクトリdef::テストの一時ディレクトリ;
use std::collections::BTreeMap;
use std::error::Error;

#[test]
fn 基準に無い入口を全て違反にし入口を起動しない() -> Result<(), Box<dyn Error>> {
    let 一時 = テストの一時ディレクトリ::try_new()?;
    let 範囲 = 走査の範囲::from木の根(一時.ディレクトリ().clone());
    let ラベル = 基準のラベル::try_new("before")?;
    let ファイル = 基準の表のファイル::ラベルから指す(範囲.照合先(), &ラベル);
    ファイル.try_書く(&基準Map::new(BTreeMap::new()))?;
    let 照合先 = 範囲.照合先().ディレクトリ().clone();
    let 照合係 = 描画の出力の照合係 {
        実行係: 入口の実行係::起動しないテストの範囲で作る(範囲),
    };
    assert!(matches!(照合係.try_照合する(&ラベル), Err(描画の出力の照合Error::照合の違反があった { 件数: 11 })));
    assert_eq!(照合先.try_中身を並べる()?.len(), 1);
    Ok(())
}
