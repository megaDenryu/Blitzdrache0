//! @explain @contract @see 目録の一辺と高さ格子の一辺が食い違う世界を、`try_世界を焼く` が縁の一致の確認で拒む仕様の回帰テスト。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「4.2 縁の一致」

#![allow(clippy::unwrap_used)]

use blitz_engine::チャンク一辺;

use super::地形の世界test準備::{地形の世界のソースを目録の一辺で書く, 地形の世界を焼く};
use crate::テストツール::テストディレクトリtest準備::作り直す;
use crate::{ソースルート, 地表層テクスチャ集の焼き方, 実行時アセットのコンパイルError, 縁の一致の確認Error};

#[test]
fn 目録の一辺と高さ格子の一辺が食い違う世界の焼きは縁の一致の確認で拒まれる() {
    let ソース = 作り直す("edge_check_side_mismatch_source");
    let 出力 = 作り直す("edge_check_side_mismatch_output");
    地形の世界のソースを目録の一辺で書く(&ソースルート::ルートから組み立てる(ソース.clone()), チャンク一辺::try_new(256.0).unwrap());
    let 結果 = 地形の世界を焼く(&ソース, &出力, 地表層テクスチャ集の焼き方::焼かない);
    let 期待する文言 = 縁の一致の確認Error::チャンク一辺不一致 {
        目録: 256.0, 高さ格子: 100.0, x: 0, z: 0
    }
    .to_string();
    assert!(matches!(&結果, Err(実行時アセットのコンパイルError::ソース不正(文言)) if *文言 == 期待する文言), "{結果:?}");
    出力.try_中身ごと消す().unwrap();
    ソース.try_中身ごと消す().unwrap();
}
