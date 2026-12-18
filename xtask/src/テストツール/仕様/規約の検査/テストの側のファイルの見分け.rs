//! @contract @see 規約の検査器が、どのファイルをテストの側として検査から外すかの仕様。
//! 参照: `_doc/設計/テストの規則と検査の実装の設計.md`「1. 持ち主」

use std::path::Path;

use crate::conform::テストのファイル::{テストのためのファイルか, 回帰テストディレクトリの下か};

#[test]
fn クレートのsrc直下のテストツールの種類の下と宣言のファイルだけが回帰テストのフォルダーでありテストの側として検査から外れる() {
    for パス in [
        "crates/blitz_sim/src/テストツール/法則/円の交差.rs",
        "crates/blitz_sim/src/テストツール/仕様.rs",
        "crates/blitz_sim/src/テストツール.rs",
        "xtask/src/テストツール/仕様/テストの側のファイルの見分け.rs",
    ] {
        assert!(回帰テストディレクトリの下か(Path::new(パス)) && テストのためのファイルか(Path::new(パス)), "{パス}");
    }
    for パス in [
        "crates/blitz_sim/src/テストツールのフォルダー.rs",
        "crates/blitz_sim/src/接触.rs",
        "crates/blitz_sim/src/接触/テストツール/x.rs",
        "crates/blitz_sim/tests/テストツール/x.rs",
        "crates/blitz_sim/src/テストツール/x.rs",
        "crates/blitz_ecs/src/テストツール/構造変更tests.rs",
    ] {
        assert!(!回帰テストディレクトリの下か(Path::new(パス)), "{パス}");
    }
}

#[test]
fn テストのファイルの名前の形を見分け英語の語の末尾がtestsになるだけの名前と型の定義のファイルはテストとみなさない() {
    assert!(テストのためのファイルか(Path::new("xtask/src/conform/親の型を丸ごと受け取る自由関数/親の型を丸ごと受け取る自由関数tests.rs")));
    assert!(テストのためのファイルか(Path::new("crates/blitz_render/src/renderer/origin_tests.rs")));
    assert!(テストのためのファイルか(Path::new("xtask/src/設計関係のモデル/設計関係の抽出/表記が名指す型tests.rs")));
    assert!(テストのためのファイルか(Path::new("crates/editor_server/tests/common/mod.rs")));
    assert!(テストのためのファイルか(Path::new("crates/blitz_app/src/input/カメラの操作意図tests.rs")));
    assert!(テストのためのファイルか(Path::new("crates/blitz_app/src/app/建物test準備.rs")));
    assert!(テストのためのファイルか(Path::new("crates/blitz_editor/src/道具の層/登録した道具listtests.rs")));
    assert!(!テストのためのファイルか(Path::new("crates/blitz_editor/src/道具の層/playlisttests.rs")));
    assert!(!テストのためのファイルか(Path::new("crates/blitz_app/src/app.rs")));
    assert!(!テストのためのファイルか(Path::new("crates/blitz_app/src/app/建物def.rs")));
}
