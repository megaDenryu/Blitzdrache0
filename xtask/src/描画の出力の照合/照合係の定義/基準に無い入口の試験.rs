use super::super::入口の実行係の定義::入口の実行係;
use super::super::基準のラベルの定義::基準のラベル;
use super::super::基準の表のファイルの定義::基準の表のファイル;
use super::super::基準の表の定義::基準の表;
use super::super::照合のエラーの定義::描画の出力の照合のエラー;
use super::super::走査の範囲の定義::走査の範囲;
use super::描画の出力の照合係;
use crate::試験の一時ディレクトリの定義::試験の一時ディレクトリ;
use std::collections::BTreeMap;
use std::error::Error;

#[test]
fn 基準に無い入口を全て違反にし入口を起動しない() -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::作る()?;
    let 範囲 = 走査の範囲::木の根を指して作る(一時.外部の道具へ渡すパス().to_path_buf());
    let ラベル = 基準のラベル::生成する("before")?;
    let ファイル = 基準の表のファイル::ラベルから指す(範囲.照合の置き場(), &ラベル);
    ファイル.書く(&基準の表::生成する(BTreeMap::new()))?;
    let 照合係 = 描画の出力の照合係 {
        実行係: 入口の実行係::起動しない試験の範囲で作る(範囲),
    };
    assert!(matches!(照合係.照合する(&ラベル), Err(描画の出力の照合のエラー::照合の違反があった { 件数: 11 })));
    assert_eq!(std::fs::read_dir(一時.外部の道具へ渡すパス().join("render_digest"))?.collect::<Result<Vec<_>, _>>()?.len(), 1);
    Ok(())
}
