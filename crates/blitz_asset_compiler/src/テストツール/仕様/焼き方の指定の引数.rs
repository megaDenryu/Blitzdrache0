//! @explain @see 散布の焼き方と遠景地形の焼き方が、引数の文字列の有無から既定どおりに決まり、台帳へ載せる文字列が指定ごとに違う仕様の回帰テスト。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「焼き方の指定」

use crate::{散布の焼き方, 遠景地形の焼き方};

#[test]
fn 散布は引数に文字列が無ければ焼く() {
    let 引数 = vec!["assets".to_string(), "target/x".to_string()];
    let (焼き方, 残り) = 散布の焼き方::引数一覧から取り出す(&引数);
    assert_eq!(焼き方, 散布の焼き方::焼く);
    assert_eq!(残り, 引数);
}

#[test]
fn 散布は引数に文字列が在れば焼かず引数から取り除く() {
    let 引数 = vec!["assets".to_string(), "--no-scatter".to_string(), "target/x".to_string()];
    let (焼き方, 残り) = 散布の焼き方::引数一覧から取り出す(&引数);
    assert_eq!(焼き方, 散布の焼き方::焼かない);
    assert_eq!(残り, vec!["assets".to_string(), "target/x".to_string()]);
}

/// @contract @purpose 文字列が無い引数一覧は「焼かない」である。既定で焼かないことが、3×3の遊ぶ世界を守る。
#[test]
fn 遠景地形は引数に文字列が無ければ焼かない() {
    let (読んだ, _) = 遠景地形の焼き方::引数一覧から取り出す(&["世界".to_string()]);
    assert_eq!(読んだ, 遠景地形の焼き方::焼かない);
}

/// @contract @purpose 台帳へ載せる文字列が指定ごとに違う。同じなら、指定を変えた実行が前の生成物を再ベイクせずに残す。
#[test]
fn 遠景地形の焼き方の台帳へ載せる文字列は指定ごとに違う() {
    assert_ne!(遠景地形の焼き方::焼く.台帳へ載せる文字列(), 遠景地形の焼き方::焼かない.台帳へ載せる文字列());
}
