//! テストの外でunwrap_used等のlintの緩和を書く形を、検査が違反にすることの仕様。
//! 参照: CLAUDE.md「機械的強制」の lint の緩和の禁止(テストモジュールでの局所allowのみ可)

use std::path::Path;

use crate::conform::不正なallow::不正なallowの緩和を検査する;

#[test]
fn テストの外でunwrap_used等のlintの緩和を書くと違反になる() {
    let 内容 = "#![allow(clippy::unwrap_used)]";
    assert_eq!(不正なallowの緩和を検査する(Path::new("src/x.rs"), 内容).len(), 1);
}

// 反証: 型の定義のファイル(`〜def.rs`)と、英語の語の末尾が`tests`になるだけのファイルを試験とみなすと、本番のファイルの緩和が試験の名目で通る。
#[test]
fn 型の定義のファイルと英語の語の末尾がtestsになるだけのファイルはテストの外としてlintの緩和を違反にする() {
    let 内容 = "#![allow(clippy::unwrap_used)]";
    for パス in ["crates/foo/src/建物def.rs", "crates/foo/src/試験def.rs", "crates/foo/src/contests.rs", "crates/foo/src/建物tests_helper.rs"] {
        assert_eq!(不正なallowの緩和を検査する(Path::new(パス), 内容).len(), 1, "{パス}");
    }
}

// 反証: 名前の途中に「試験」を含むだけのファイルまで許すと、本番のファイルの緩和が試験の名目で通る。
#[test]
fn 名前の途中に試験を含むだけのファイルはテストの外としてlintの緩和を違反にする() {
    let 内容 = "#![allow(clippy::unwrap_used)]";
    for パス in ["crates/foo/src/試験の手順.rs", "crates/foo/src/試験.rs", "crates/foo/src/受理の試験の材料.rs"] {
        assert_eq!(不正なallowの緩和を検査する(Path::new(パス), 内容).len(), 1, "{パス}");
    }
}
