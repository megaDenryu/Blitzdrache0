//! 統合した結果の区分の上限を固定するテスト。

use std::path::Path;

use super::*;

#[test]
fn 統合した結果の区分は百五十行を超えたら違反になる() {
    let 許容 = 超過を許すファイル {
        パス: "crates/x/src/y.rs",
        超過を許した理由: "テストのための理由",
    };
    let 上限 = Some(統合した結果の上限行数);
    assert!(許容.行数を判定する(Path::new("crates/x/src/y.rs"), 統合した結果の上限行数, 上限).is_empty());
    assert_eq!(許容.行数を判定する(Path::new("crates/x/src/y.rs"), 統合した結果の上限行数 + 1, 上限).len(), 1);
}
