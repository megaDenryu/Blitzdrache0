//! 規約の検査器が、どのファイルをテストの側として検査から外すかの仕様。
//! 参照: `_doc/設計/テストの規則と検査の実装の設計.md`「1. 持ち主」

use std::path::Path;

use crate::conform::試験のファイル::{回帰テストの置き場の下か, 試験のためのファイルか};

#[test]
fn クレートのsrc直下のテストツールの種類の下と宣言のファイルだけが回帰テストの置き場でありテストの側として検査から外れる() {
    for パス in [
        "crates/blitz_sim/src/テストツール/法則/円の交差.rs",
        "crates/blitz_sim/src/テストツール/仕様.rs",
        "crates/blitz_sim/src/テストツール.rs",
        "xtask/src/テストツール/仕様/テストの側のファイルの見分け.rs",
    ] {
        assert!(回帰テストの置き場の下か(Path::new(パス)) && 試験のためのファイルか(Path::new(パス)), "{パス}");
    }
    for パス in [
        "crates/blitz_sim/src/テストツールの置き場.rs",
        "crates/blitz_sim/src/接触.rs",
        "crates/blitz_sim/src/接触/テストツール/x.rs",
        "crates/blitz_sim/tests/テストツール/x.rs",
        "crates/blitz_sim/src/テストツール/x.rs",
        "crates/blitz_ecs/src/テストツール/構造変更tests.rs",
    ] {
        assert!(!回帰テストの置き場の下か(Path::new(パス)), "{パス}");
    }
}
