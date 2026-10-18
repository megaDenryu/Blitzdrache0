//! 斜線で区切った表記の読み取りの往復の回帰テスト。担当するのは、ファイルの表記が名前1つと入れ子の両方を読み表記どおりに表示することと、読んだ表記を繋いだファイルから基準からの相対を計算すると元の表記に戻ることである。

#![allow(clippy::unwrap_used)]

use crate::{相対ファイルパス, 絶対ディレクトリパス};

#[test]
fn ファイルの表記は名前1つと入れ子の両方を読み表記どおりに表示する() {
    assert_eq!(相対ファイルパス::try_from斜線で区切った表記("catalog.blitzcatalog").unwrap().to_string(), "catalog.blitzcatalog");
    assert_eq!(相対ファイルパス::try_from斜線で区切った表記("textures/草/base.png").unwrap().to_string(), "textures/草/base.png");
}

#[test]
fn 読んだ表記を繋いだファイルからディレクトリからの相対を計算すると元の表記に戻る() {
    let ルート = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap();
    let 相対 = 相対ファイルパス::try_from斜線で区切った表記("世界/chunk_x0_z0.json").unwrap();
    let ファイル = ルート.相対ファイルパスを繋ぐ(&相対);
    assert_eq!(相対ファイルパス::calc基準からファイルへの相対(&ルート, &ファイル), Some(相対));
}
