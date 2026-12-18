//! @explain `ファイル保管庫`が楽曲の版ごとの正本(形式版を持たない旧版・形式版1・小節数の欄が欠けた形式版2・現在の形式版2・未対応の新しい版)を
//! 読むときの挙動を確認する。

use crate::プロジェクト保管庫;

// @see 参照: `_doc/設計/楽曲エディター.md`「判断10」
#[test]
fn 形式版の欄を持たない旧版の正本は現在の形へ変換して読める() {
    let (一時, 保管庫) = crate::テストツール::保管庫を作る("music_legacy_version");
    let mut 旧版の保存の文字列 = serde_json::to_value(crate::テストツール::楽曲の例()).unwrap();
    assert!(旧版の保存の文字列.as_object_mut().unwrap().remove("形式版").is_some());
    一時.楽曲の正本を置く("テストの楽曲", &serde_json::to_string_pretty(&旧版の保存の文字列).unwrap());

    let 読んだ楽曲 = 保管庫.try_楽曲を読む(&crate::テストツール::名乗りを作る("テストの楽曲")).unwrap().unwrap();
    assert_eq!(読んだ楽曲.形式版, crate::楽曲の現在の形式版);
    assert_eq!(読んだ楽曲, crate::テストツール::楽曲の例());
}

// @see 参照: `_doc/設計/楽曲エディター.md`「判断10」
#[test]
fn 形式版1の正本はパターンへ既定の小節数を補って読める() {
    let (一時, 保管庫) = crate::テストツール::保管庫を作る("music_format_version_1");
    let mut 形式版1の保存の文字列 = serde_json::to_value(crate::テストツール::楽曲の例()).unwrap();
    形式版1の保存の文字列["形式版"] = serde_json::json!(1);
    for パターン in 形式版1の保存の文字列["パターン一覧"].as_array_mut().unwrap() {
        パターン.as_object_mut().unwrap().remove("小節数").unwrap();
    }
    一時.楽曲の正本を置く("テストの楽曲", &serde_json::to_string_pretty(&形式版1の保存の文字列).unwrap());

    let 読んだ楽曲 = 保管庫.try_楽曲を読む(&crate::テストツール::名乗りを作る("テストの楽曲")).unwrap().unwrap();
    assert_eq!(読んだ楽曲.形式版, crate::楽曲の現在の形式版);
    assert_eq!(読んだ楽曲.パターン一覧[0].小節数, crate::新しいパターンの既定の小節数);
    assert_eq!(読んだ楽曲, crate::テストツール::楽曲の例());
}

// @see 参照: `_doc/設計/楽曲エディター.md`「判断10」
#[test]
fn 小節数の欄が欠けた形式版2の正本は形式版1として移行せず読みが拒む() {
    let (一時, 保管庫) = crate::テストツール::保管庫を作る("music_format_version_2_without_bar_count");
    let mut 欠けた形式版2の保存の文字列 = serde_json::to_value(crate::テストツール::楽曲の例()).unwrap();
    for パターン in 欠けた形式版2の保存の文字列["パターン一覧"].as_array_mut().unwrap() {
        パターン.as_object_mut().unwrap().remove("小節数").unwrap();
    }
    一時.楽曲の正本を置く("テストの楽曲", &serde_json::to_string_pretty(&欠けた形式版2の保存の文字列).unwrap());

    assert!(保管庫.try_楽曲を読む(&crate::テストツール::名乗りを作る("テストの楽曲")).is_err());
}

// @see 参照: `_doc/設計/楽曲エディター.md`「判断10」
#[test]
fn 現在の形式版2の正本はそのまま読める() {
    let (_一時, 保管庫) = crate::テストツール::保管庫を作る("music_format_version_2");
    保管庫.try_楽曲を検証して保存する(crate::テストツール::楽曲の例()).unwrap();
    let 読んだ楽曲 = 保管庫.try_楽曲を読む(&crate::テストツール::名乗りを作る("テストの楽曲")).unwrap().unwrap();
    assert_eq!(読んだ楽曲.形式版, 2);
    assert_eq!(読んだ楽曲, crate::テストツール::楽曲の例());
}

// @see 参照: `_doc/設計/楽曲エディター.md`「判断10」
#[test]
fn 現在より新しい形式版の正本は読みが拒む() {
    let (一時, 保管庫) = crate::テストツール::保管庫を作る("music_future_version");
    let mut 新しい版の保存の文字列 = serde_json::to_value(crate::テストツール::楽曲の例()).unwrap();
    新しい版の保存の文字列["形式版"] = serde_json::json!(crate::楽曲の現在の形式版 + 1);
    一時.楽曲の正本を置く("テストの楽曲", &serde_json::to_string_pretty(&新しい版の保存の文字列).unwrap());

    assert!(保管庫.try_楽曲を読む(&crate::テストツール::名乗りを作る("テストの楽曲")).is_err());
}
