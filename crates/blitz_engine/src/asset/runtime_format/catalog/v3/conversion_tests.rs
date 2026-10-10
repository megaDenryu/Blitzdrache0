//! 版3から最新版への変換検査。

#![allow(clippy::unwrap_used)]

use blitz_file::相対ファイルパス;

use super::super::super::{アセット形式版, try_実行時アセットを格納する, 実行時アセットKind};
use crate::asset::{アセットID, アセットメタデータ, ファイルに書くカタログ, 世界の由来, try_実行時形式からカタログを読む};

#[test]
fn 版3を由来なし高さ場標本数0の最新版へ変換する() {
    let mut カタログ = ファイルに書くカタログ::empty();
    let id = アセットID::try_new("height_field").unwrap();
    カタログ.詳細を登録する(id.clone(), 相対ファイルパス::try_from斜線で区切った表記("height.blitzasset").unwrap(), Vec::new(), アセットメタデータ::default());
    let 内容 = super::write::カタログ内容を書く(&カタログ).unwrap();
    let バイト列 = try_実行時アセットを格納する(アセット形式版::V3, 実行時アセットKind::カタログ, &内容).unwrap();
    let 読み取り = try_実行時形式からカタログを読む(&バイト列).unwrap();
    assert_eq!(読み取り.世界の由来(), 世界の由来::生成による由来を持たない);
    assert_eq!(読み取り.項目を参照する(&id).unwrap().メタデータ().高さ場の標本数.値(), 0);
}
