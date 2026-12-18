use std::path::Path;

use crate::conform::見本の緩い規約::ゲームのルールの見本の区画;

fn 見本のコードか(パス: &Path) -> bool {
    ゲームのルールの見本の区画.含むか(パス)
}

#[test]
fn 見本のコード以外は対象から外さない() {
    assert!(見本のコードか(Path::new("crates/blitz_game_rules/src/見本.rs")));
    assert!(見本のコードか(Path::new("crates/blitz_game_rules/src/見本/歩くだけdef/移動.rs")));
    assert!(!見本のコードか(Path::new("crates/blitz_game_rules/src/見本/説明.md")));
    assert!(!見本のコードか(Path::new("crates/blitz_game_rules/src/見本だが別/定義.rs")));
    assert!(!見本のコードか(Path::new("crates/blitz_game_rules/src/人物のいる世界を歩くdef.rs")));
    assert!(!見本のコードか(Path::new("crates/blitz_engine/src/見本/定義.rs")));
}
