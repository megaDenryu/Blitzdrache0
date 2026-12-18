//! @contract @see テストの外でunwrap_used等のlintの緩和を書く形を、検査が違反にすることの仕様。
//! 参照: `.claude/規約/検査とコード健康診断.md` の「機械的強制（変更禁止の設定）」の lint の緩和の禁止(テストモジュールでの局所allowのみ可)

use std::path::Path;

use crate::conform::不正なallow::不正なallowの緩和を検査する;

struct 緩和の場所の見本 {
    名前: &'static str,
    パス: &'static str,
}

#[test]
fn テストの外でunwrap_used等のlintの緩和を書くと違反になる() {
    let 内容 = "#![allow(clippy::unwrap_used)]";
    let 見本一覧 = [
        緩和の場所の見本 {
            名前: "ふつうの本番のファイル",
            パス: "src/x.rs",
        },
        緩和の場所の見本 {
            名前: "型の定義のファイル",
            パス: "crates/foo/src/建物def.rs",
        },
        緩和の場所の見本 {
            名前: "名前がテストで始まる型の定義のファイル",
            パス: "crates/foo/src/テストdef.rs",
        },
        緩和の場所の見本 {
            名前: "英語の語の末尾がtestsになるだけのファイル",
            パス: "crates/foo/src/contests.rs",
        },
        緩和の場所の見本 {
            名前: "末尾が tests_helper のファイル",
            パス: "crates/foo/src/建物tests_helper.rs",
        },
        緩和の場所の見本 {
            名前: "名前の途中にテストを含むだけのファイル",
            パス: "crates/foo/src/テストの手順.rs",
        },
        緩和の場所の見本 {
            名前: "名前がテストだけのファイル",
            パス: "crates/foo/src/テスト.rs",
        },
        緩和の場所の見本 {
            名前: "名前の途中にテストを含む材料のファイル",
            パス: "crates/foo/src/受理のテストの材料.rs",
        },
    ];
    for 見本 in 見本一覧 {
        assert_eq!(不正なallowの緩和を検査する(Path::new(見本.パス), 内容).len(), 1, "{}: {}", 見本.名前, 見本.パス);
    }
}
