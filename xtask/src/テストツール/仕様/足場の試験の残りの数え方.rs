//! 守る試験の置き場の外にある試験の関数を、足場の試験の残りとして数える仕様。
//! 参照: CLAUDE.md「テストの方針」の「固定すること」

use std::path::Path;

use crate::conform::足場の試験の検査::find置き場の外の試験;

const 試験を持つ見本: &str = "fn 本体() {}\n\n#[test]\nfn 確かめる() {}\n\n#[tokio::test]\nasync fn 非同期で確かめる() {}\n";
const 試験の記述だけを持つ見本: &str = "// #[test] はコメントの中にある\nconst 文面: &str = \"#[test]\";\nfn 本体() {}\n";

#[test]
fn テストツールの外にある試験を足場の試験の残りとして数える() {
    let 位置一覧 = find置き場の外の試験(Path::new("crates/blitz_sim/src/接触.rs"), 試験を持つ見本);
    assert_eq!(位置一覧.iter().map(|位置| 位置.行番号()).collect::<Vec<_>>(), vec![3, 6]);
    assert!(位置一覧.iter().all(|位置| !位置.足場の試験の消し忘れか()));

    let 足場の位置一覧 = find置き場の外の試験(Path::new("crates/blitz_sim/src/接触足場tests.rs"), 試験を持つ見本);
    assert_eq!(足場の位置一覧.len(), 2);
    assert!(足場の位置一覧.iter().all(|位置| 位置.足場の試験の消し忘れか()));

    assert!(find置き場の外の試験(Path::new("crates/blitz_sim/src/テストツール/法則/円の交差.rs"), 試験を持つ見本).is_empty());
    assert!(find置き場の外の試験(Path::new("crates/blitz_sim/src/テストツール.rs"), 試験を持つ見本).is_empty());
    assert!(find置き場の外の試験(Path::new("crates/blitz_sim/src/接触.rs"), 試験の記述だけを持つ見本).is_empty());
}
