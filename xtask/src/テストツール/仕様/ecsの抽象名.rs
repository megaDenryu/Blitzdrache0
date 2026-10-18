//! blitz_ecs の中で一般的な ECS の抽象名を使うと違反になり、ほかのクレートは巻き添えにしないことを確かめる。
//! 参照: `_doc/設計/ゲーム世界の個体群の基盤.md`「判断1」

use std::path::Path;

use crate::conform::ecsの抽象名::個体群の基盤の抽象名を検査する;

#[test]
fn blitz_ecs_の中で一般的な_ecs_の抽象名を使うと違反になりほかのクレートは巻き添えにしない() {
    let 原文 = concat!("pub struct Wor", "ld;\n");
    assert_eq!(個体群の基盤の抽象名を検査する(Path::new("crates/blitz_ecs/src/lib.rs"), 原文).len(), 1);
    assert!(個体群の基盤の抽象名を検査する(Path::new("crates/blitz_app/src/世界実行def/個体の識別子.rs"), 原文).is_empty());
}
