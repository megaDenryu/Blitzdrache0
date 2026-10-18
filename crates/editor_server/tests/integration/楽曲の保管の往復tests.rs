//! `ファイル保管庫`の楽曲の保存往復を確かめる。
//! 版ごとの読み込みの挙動は兄弟の`楽曲の保管の版の移行tests`が持つ。
#![allow(clippy::unwrap_used)]
#![allow(non_snake_case)]

use editor_server::{トラックKind, プロジェクト保管庫, 楽器};

#[test]
fn 保存して読み戻すと同じ値になる() {
    let (_一時, 保管庫) = crate::common::保管庫を作る("music_roundtrip");
    保管庫.try_楽曲を検証して保存する(crate::common::楽曲の例()).unwrap();
    assert_eq!(保管庫.try_楽曲を読む(&crate::common::名乗りを作る("試験の楽曲")).unwrap(), Some(crate::common::楽曲の例()));
}

#[test]
fn 伴奏のトラックへ弦楽合奏を置いた楽曲は保存の往復を通る() {
    let (_一時, 保管庫) = crate::common::保管庫を作る("music_instrument_range_ok");
    let mut 楽曲 = crate::common::楽曲の例();
    楽曲.トラック構成[0].種類 = トラックKind::伴奏;
    楽曲.トラック構成[0].楽器 = 楽器::弦楽合奏;
    保管庫.try_楽曲を検証して保存する(楽曲.clone()).unwrap();
    assert_eq!(保管庫.try_楽曲を読む(&crate::common::名乗りを作る("試験の楽曲")).unwrap(), Some(楽曲));
}
