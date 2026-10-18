//! 行数の検査が、コードの行だけを数え、利用者が手で書くGraphiteのマクロの本体の行を数えから除くことの仕様。
//! 参照: CLAUDE.md「機械的強制」の100行の検査と、「ファイル・関数の分割」のGraphiteのマクロの本体の扱い

use std::path::Path;

use crate::conform::行数::{行数の上限超過を検査する, 行数を数える};
use crate::conform::行数の超過を許す台帳::上限行数;

/// マクロの外に `外の行数` 行、schemaの本体に `本体の行数` 行のコードを持つRustの原文。開きと閉じの区切り記号の行はマクロの外に数える。
fn graphiteの宣言を含む原文(外の行数: usize, 本体の行数: usize) -> String {
    let mut 原文 = String::from("graphite::dynamic_graph_schema! {\n");
    原文.push_str(&"    node 地点;\n".repeat(本体の行数));
    原文.push_str("}\n");
    原文.push_str(&"fn 手書き() {}\n".repeat(外の行数.saturating_sub(2)));
    原文
}

#[test]
fn コメントだけの行と空行は行数に数えない() {
    assert_eq!(行数を数える("//! 見出し\n\n/// 説明\nlet a = 1;\n"), 1);
}

#[test]
fn Graphiteのマクロの本体の行は数えずマクロの外のコードの行が100行以内なら違反にしない() {
    let 原文 = graphiteの宣言を含む原文(上限行数, 300);
    assert!(行数の上限超過を検査する(Path::new("crates/x/src/行数の試験の宣言.rs"), &原文).is_empty());
}

#[test]
fn Graphiteのマクロの外のコードの行が100行を超えたら違反にし除いたマクロの本体の行数を説明に添える() {
    let 原文 = graphiteの宣言を含む原文(上限行数 + 1, 300);
    let 違反一覧 = 行数の上限超過を検査する(Path::new("crates/x/src/行数の試験の宣言.rs"), &原文);
    assert_eq!(違反一覧.len(), 1);
    assert!(違反一覧[0].説明.contains("コードの行が101行"), "{}", 違反一覧[0].説明);
    assert!(違反一覧[0].説明.contains("本体の300行を除いて"), "{}", 違反一覧[0].説明);
}
