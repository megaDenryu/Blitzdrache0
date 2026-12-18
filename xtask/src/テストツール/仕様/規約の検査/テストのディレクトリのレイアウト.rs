//! @contract @see クレートのtests直下にrsファイルを置く形を、検査が違反にすることの仕様。
//! 参照: `.claude/規約/コード/分割.md` の「ファイル・関数の分割」の tests/ の直下の扱い

use std::path::Path;

use crate::conform::テストのディレクトリのレイアウト::{テストの直置きか, テストファイルの直置きを検査する};

#[test]
fn クレートのtests直下にrsファイルを置くと違反になる() {
    assert!(テストの直置きか(Path::new("crates/editor_server/tests/music_routes.rs")));
    assert_eq!(テストファイルの直置きを検査する(Path::new("crates/editor_server/tests/music_routes.rs")).len(), 1);
}
