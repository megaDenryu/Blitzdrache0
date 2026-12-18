//! @contract @see blitz_ecs の中で一般的な ECS の抽象名を使うと違反になり、ほかのクレートは巻き添えにしないことを確かめる。
//! 参照: `_doc/設計/ゲーム世界の個体群の基盤.md`「判断1」

use std::path::Path;

use crate::conform::ecsの抽象名::個体群の基盤の抽象名を検査する;

struct 配置の見本 {
    名前: &'static str,
    パス: &'static str,
    期待する違反の件数: usize,
}

#[test]
fn blitz_ecsの中で一般的なecsの抽象名を使うと違反になりほかのクレートは巻き添えにしない() {
    let 原文 = concat!("pub struct Wor", "ld;\n");
    let 見本一覧 = [
        配置の見本 {
            名前: "blitz_ecs の中は違反",
            パス: "crates/blitz_ecs/src/lib.rs",
            期待する違反の件数: 1,
        },
        配置の見本 {
            名前: "ほかのクレートは巻き添えにしない",
            パス: "crates/blitz_world_execution/src/世界実行def/個体の識別子.rs",
            期待する違反の件数: 0,
        },
    ];
    for 見本 in 見本一覧 {
        assert_eq!(個体群の基盤の抽象名を検査する(Path::new(見本.パス), 原文).len(), 見本.期待する違反の件数, "{}", 見本.名前);
    }
}
