use crate::テストの一時ファイルのパスの宣言::テストの一時ファイルのパス;

use super::{try_シーンを実行時形式へ格納する, アセットID, カタログ, シーンデータ, 実行時シーンのファイル};

#[test]
fn カタログの実行時形式を読み生成物だけを監視対象にする() {
    let mut 期待 = シーンデータ::fromテストのベースカラーの画素と金属度係数(vec![10, 20, 30, 255], 0.2);
    let Ok(バイト列) = try_シーンを実行時形式へ格納する(&期待) else {
        panic!("試験用シーンを実行時形式へ格納できなかった");
    };
    let パス = テストの一時ファイルのパス::osの一時ディレクトリから組み立てる().テストの生成物("runtime_loader_test");
    if let Err(誤り) = パス.try_一時ファイル経由で書き込む(&バイト列) {
        panic!("試験用実行時アセットを書けなかった: {誤り}");
    }
    let Ok(id) = アセットID::try_new("runtime_loader_test") else {
        panic!("テスト用アセットIDを作れなかった");
    };
    let mut カタログ = カタログ::empty();
    カタログ.登録する(id.clone(), パス.clone());
    let Some(ファイル) = 実行時シーンのファイル::fromカタログの安定id(&カタログ, &id) else {
        panic!("カタログへ登録した安定IDからファイルを作れなかった");
    };
    let 結果 = ファイル.try_読み込む();
    let 削除結果 = パス.try_消す();
    assert!(削除結果.is_ok(), "試験用実行時アセットを削除できなかった");

    期待.参照ファイル一覧.push(パス.外部の道具へ渡すパス().to_path_buf());
    assert_eq!(結果.map_err(|誤り| 誤り.to_string()), Ok(期待));
}

#[test]
fn 未登録idからはファイルを作れない() {
    let Ok(id) = アセットID::try_new("missing") else {
        panic!("テスト用アセットIDを作れなかった");
    };
    assert!(実行時シーンのファイル::fromカタログの安定id(&カタログ::empty(), &id).is_none());
}
