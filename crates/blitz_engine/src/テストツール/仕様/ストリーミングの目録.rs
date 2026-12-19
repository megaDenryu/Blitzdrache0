//! @purpose @see チャンク目録とチャンク一辺が、二重の登録と不正な長さを拒み、目録に無い座標を世界の端として扱う仕様の回帰テスト。
//! 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_世界.md`「3.1 チャンク座標とチャンク目録」

use crate::テストツール::チャンク目録test準備::テスト用目録;
use crate::{アセットID, チャンク一辺, チャンク座標, チャンク目録の登録Error, チャンク目録の項目};

// @see 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_世界.md`「3.1 チャンク座標とチャンク目録」
#[test]
fn チャンク目録は同じ座標への二重の登録を拒む() {
    let mut 目録 = テスト用目録();
    let Ok(アセット) = アセットID::try_new("別のアセット") else {
        panic!("テスト用IDを生成できなかった");
    };
    assert!(matches!(目録.try_登録する(チャンク座標::new(0, 0), チャンク目録の項目::from地形(アセット)), Err(チャンク目録の登録Error::座標重複(_))));
}

// @see 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_世界.md`「3.1 チャンク座標とチャンク目録」
#[test]
fn 目録に無い座標は世界の端として値なしを返す() {
    let 目録 = テスト用目録();
    assert!(目録.項目を参照する(チャンク座標::new(9, 9)).is_none());
    assert!(!目録.存在するか(チャンク座標::new(9, 9)));
}

// @see 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_世界.md`「3.1 チャンク座標とチャンク目録」
#[test]
fn チャンク一辺は正で有限でない長さを拒む() {
    for 長さ in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(チャンク一辺::try_new(長さ).is_err(), "{長さ}");
    }
}
