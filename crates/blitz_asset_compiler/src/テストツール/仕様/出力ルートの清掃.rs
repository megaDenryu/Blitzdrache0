//! @explain @see 実行時形式の出力ルートの清掃と全消去が、残すものを残し、ほかの項目を消す仕様の回帰テスト。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「出力ルート」

#![allow(clippy::unwrap_used)]

use blitz_engine::{アセットID, 実行時アセットのパス};
use blitz_file::ディレクトリの中の項目;

use crate::テストツール::テストディレクトリtest準備::{作らない子のディレクトリ, 作り直す, 直下のファイル};
use crate::実行時形式の出力ルート;

#[test]
fn 現行対象外の削除はカタログとチャンク目録と生成台帳と渡した安定idの生成物を残しほかの項目を消す() {
    let ディレクトリ = 作り直す("output_cleanup_residual");
    let ルート = 実行時形式の出力ルート::ディレクトリを作らずに指す(ディレクトリ.clone());
    let 宣言 = 実行時アセットのパス::ルートから組み立てる(ディレクトリ.clone());
    let 残すid = アセットID::try_new("kept").unwrap();
    let 消すid = アセットID::try_new("residual").unwrap();
    ルート.try_write実行時カタログ(b"catalog").unwrap();
    ルート.try_writeチャンク目録(b"directory", 0).unwrap();
    宣言.生成台帳().try_一時ファイル経由で書き込む(b"ledger").unwrap();
    ルート.try_writeアセット(&残すid, b"asset").unwrap();
    宣言.生成物(&消すid).unwrap().try_一時ファイル経由で書き込む(b"old").unwrap();
    let 見知らぬファイル = 直下のファイル(&ディレクトリ, "stray.txt");
    見知らぬファイル.try_一時ファイル経由で書き込む(b"old").unwrap();
    let 見知らぬディレクトリ = 作らない子のディレクトリ(&ディレクトリ, "old");
    見知らぬディレクトリ.try_ディレクトリを作る().unwrap();
    ルート.try_現行対象外を削除する(std::slice::from_ref(&残すid)).unwrap();
    assert!(宣言.カタログ().在るか());
    assert!(宣言.チャンク目録().在るか());
    assert!(宣言.生成台帳().在るか());
    assert!(宣言.生成物(&残すid).unwrap().在るか());
    assert!(!宣言.生成物(&消すid).unwrap().在るか());
    assert!(!見知らぬファイル.在るか());
    assert!(!見知らぬディレクトリ.在るか());
    ディレクトリ.try_中身ごと消す().unwrap();
}

#[test]
fn 全消去は出力ルート自身を残して直下を全部消す() {
    let ディレクトリ = 作り直す("output_cleanup_all");
    let ルート = 実行時形式の出力ルート::ディレクトリを作らずに指す(ディレクトリ.clone());
    let 宣言 = 実行時アセットのパス::ルートから組み立てる(ディレクトリ.clone());
    作らない子のディレクトリ(&ディレクトリ, "old").try_ディレクトリを作る().unwrap();
    宣言.カタログ().try_一時ファイル経由で書き込む(b"old").unwrap();
    ルート.try_生成物を削除する().unwrap();
    assert!(ディレクトリ.在るか());
    assert_eq!(ディレクトリ.try_中身を並べる().unwrap(), Vec::<ディレクトリの中の項目>::new());
    ディレクトリ.try_中身ごと消す().unwrap();
}
