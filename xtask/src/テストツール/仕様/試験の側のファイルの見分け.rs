//! 規約の検査器が、どのファイルを試験の側として検査から外すかの仕様。
//! 参照: CLAUDE.md「テストの方針」の「固定すること」

use std::path::Path;

use crate::conform::試験のファイル::試験のためのファイルか;

#[test]
fn テストツールの下のファイルとテストツールの宣言のファイルを試験の側とみなす() {
    for パス in [
        "crates/blitz_sim/src/テストツール/法則/円の交差.rs",
        "crates/blitz_sim/src/テストツール.rs",
        "xtask/src/テストツール/仕様/試験の側のファイルの見分け.rs",
    ] {
        assert!(試験のためのファイルか(Path::new(パス)), "{パス}");
    }
    for パス in ["crates/blitz_sim/src/テストツールの置き場.rs", "crates/blitz_sim/src/接触.rs"] {
        assert!(!試験のためのファイルか(Path::new(パス)), "{パス}");
    }
}
