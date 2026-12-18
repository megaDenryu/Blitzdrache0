//! @explain @see アニメーションの仕様の回帰テスト。
//! 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_描画の準備.md`「8. アニメーション」

use crate::animation::{姿勢のブレンド係数, 姿勢のブレンド係数の生成Error};

// @contract 0と1の端はどちらも受け入れる。非有限の値は0以上1以下に入らないため、同じ選択肢で拒まれる。
#[test]
fn 姿勢のブレンド係数は0以上1以下でない値と非有限の値を拒む() {
    let mut 失敗list: Vec<String> = [-0.01, 1.01, -1.0, 100.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY]
        .into_iter()
        .filter(|値| !matches!(姿勢のブレンド係数::try_new(*値), Err(姿勢のブレンド係数の生成Error::範囲の外 { .. })))
        .map(|値| format!("係数{値}が拒まれなかった"))
        .collect();
    失敗list.extend([0.0, 0.5, 1.0].into_iter().filter(|値| 姿勢のブレンド係数::try_new(*値).is_err()).map(|値| format!("係数{値}が拒まれた")));
    assert!(失敗list.is_empty(), "{}", 失敗list.join("\n"));
}
