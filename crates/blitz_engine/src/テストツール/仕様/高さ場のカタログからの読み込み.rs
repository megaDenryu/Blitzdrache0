//! @see 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_世界.md`「5.2 高さと面の問い合わせ」
#![allow(clippy::unwrap_used)]
use crate::テストの一時ファイルのパスの宣言::テストの一時ファイルのパス;
use crate::テストツール::高さ場の問い合わせtest準備::calc検査用の高さ場;
use crate::高さ場::try_高さ場を実行時形式へ格納する;
use crate::高さ場::{世界の高さ場の安定IDの文字列, 高さ場のreadError, 高さ場の読み取り器};
use crate::{アセットID, カタログ};

#[test]
fn カタログからの高さ場の読み込みは登録なしと正しい生成物と読めない生成物を区別する() {
    let mut カタログ = カタログ::empty();
    assert_eq!(高さ場の読み取り器::try_カタログから読み込む(&カタログ).unwrap(), 高さ場の読み取り器::高さ場を持たない世界);
    let パス = テストの一時ファイルのパス::osの一時ディレクトリから組み立てる().テストの生成物("d4b_height_catalog");
    assert!(!パス.在るか(), "未作成ファイルの前提が崩れた");
    カタログ.登録する(アセットID::try_new(世界の高さ場の安定IDの文字列).unwrap(), パス.clone());
    assert!(matches!(高さ場の読み取り器::try_カタログから読み込む(&カタログ), Err(高さ場のreadError::ファイル読込失敗(_))));
    パス.try_一時ファイル経由で書き込む(b"broken").unwrap();
    let 壊れた結果 = 高さ場の読み取り器::try_カタログから読み込む(&カタログ);
    パス.try_消す().unwrap();
    assert!(matches!(壊れた結果, Err(高さ場のreadError::形式不正(_))));
    let 高さ場 = calc検査用の高さ場();
    パス.try_一時ファイル経由で書き込む(&try_高さ場を実行時形式へ格納する(&高さ場).unwrap()).unwrap();
    let 読んだ結果 = 高さ場の読み取り器::try_カタログから読み込む(&カタログ);
    パス.try_消す().unwrap();
    assert_eq!(読んだ結果.unwrap(), 高さ場の読み取り器::高さ場を持つ世界(高さ場));
}
