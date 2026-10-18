use std::time::{Duration, Instant};

use blitz_file::絶対ファイルパス;

use crate::テストの一時ファイルのパスの宣言::テストの一時ファイルのパス;
use crate::{
    try_シーンを実行時形式へ格納する, アセットID, カタログ, シーンデータ, ストリーミングの台帳tests::calc候補集合, チャンクの読み込みError, チャンク台帳, チャンク読込器, チャンク読込完了, チャンク読込設定, リセット世代, 実行時シーンの読み込みError,
    準備完了結果,
};

#[path = "ストリーミングの読込器tests/設定tests.rs"]
mod 設定tests;

#[test]
fn 版付きシーンをワーカーで読み台帳へ完了を接続する() {
    let シーン = シーンデータ::fromテストのベースカラーの画素と金属度係数(vec![10, 20, 30, 255], 0.2);
    let Ok(バイト列) = try_シーンを実行時形式へ格納する(&シーン) else {
        panic!("試験用シーンを格納できなかった");
    };
    let (パス, id, カタログ) = 試験ファイルを作る("success", &バイト列);
    let 候補集合 = calc候補集合(0.0, 0);
    let チャンク = 候補集合[0].要求().座標();
    let mut 台帳 = チャンク台帳::empty();
    assert!(台帳.try_apply必要集合(&候補集合).is_ok());
    let 読込器 = 起動する();
    let 世代 = リセット世代::default();
    assert!(読込器.try_読込を要求する(チャンク, &id, &カタログ, 世代).is_ok());
    assert_eq!(台帳.try_読込を開始する(チャンク), Ok(()));
    let 完了 = 完了を待つ(&読込器);
    assert_eq!(完了.チャンク(), チャンク);
    // 完了は投入時の世代をそのまま持ち帰る。リセットの前後で同じ座標へ並んだ2件を呼出し側が見分ける唯一の手掛かりである。
    assert_eq!(完了.世代(), 世代);
    let Ok(成果) = 完了.try_結果() else {
        panic!("ワーカー読込が失敗した");
    };
    assert_eq!(成果.読込バイト数, バイト列.len());
    assert_eq!(成果.シーン.描画対象一覧().len(), 1);
    let Ok(ram実測バイト数) = u64::try_from(成果.読込バイト数) else {
        panic!("読込バイト数をu64へ変換できなかった");
    };
    assert_eq!(台帳.try_apply準備完了(チャンク, ram実測バイト数), Ok(準備完了結果::GPU転送待ち));
    assert!(パス.try_消す().is_ok());
}

#[test]
fn 壊れた生成物と未登録idを型付きエラーにする() {
    let (パス, id, カタログ) = 試験ファイルを作る("broken", b"broken");
    let 読込器 = 起動する();
    let 世代 = リセット世代::default();
    assert!(読込器.try_読込を要求する(crate::チャンク座標::new(7, 0), &id, &カタログ, 世代).is_ok());
    assert!(matches!(完了を待つ(&読込器).try_結果(), Err(実行時シーンの読み込みError::形式不正(_))));
    let Ok(未登録) = アセットID::try_new("missing") else {
        panic!("未登録試験IDを作れなかった");
    };
    assert!(matches!(読込器.try_読込を要求する(crate::チャンク座標::new(8, 0), &未登録, &カタログ, 世代), Err(チャンクの読み込みError::カタログ未登録(_))));
    assert!(パス.try_消す().is_ok());
}

fn 起動する() -> チャンク読込器 {
    設定で起動する(チャンク読込設定::default())
}

fn 設定で起動する(設定: チャンク読込設定) -> チャンク読込器 {
    match チャンク読込器::try_起動する(設定) {
        Ok(読込器) => 読込器,
        Err(誤り) => panic!("試験用ワーカーを起動できなかった: {誤り}"),
    }
}

fn 完了を待つ(読込器: &チャンク読込器) -> チャンク読込完了 {
    let 期限 = Instant::now() + Duration::from_secs(2);
    loop {
        match 読込器.try_完了を取り出す() {
            Ok(Some(完了)) => return 完了,
            Ok(None) if Instant::now() < 期限 => std::thread::yield_now(),
            Ok(None) => panic!("チャンク読込が期限内に完了しなかった"),
            Err(誤り) => panic!("チャンク読込完了を受信できなかった: {誤り}"),
        }
    }
}

fn 試験ファイルを作る(名前: &str, バイト列: &[u8]) -> (絶対ファイルパス, アセットID, カタログ) {
    let パス = テストの一時ファイルのパス::osの一時ディレクトリから組み立てる().テストの生成物(&format!("chunk_loader_{名前}"));
    if let Err(誤り) = パス.try_一時ファイル経由で書き込む(バイト列) {
        panic!("試験用生成物を書けなかった: {誤り}");
    }
    let id = match アセットID::try_new(名前) {
        Ok(id) => id,
        Err(誤り) => panic!("試験用IDを作れなかった: {誤り}"),
    };
    let mut カタログ = カタログ::empty();
    カタログ.登録する(id.clone(), パス.clone());
    (パス, id, カタログ)
}
