//! クレートのtests直下にrsファイルを置く形を、検査が違反にすることの仕様。
//! 参照: CLAUDE.md「ファイル・関数の分割」の tests/ の直下の扱い

use std::path::Path;

use crate::conform::試験のディレクトリのレイアウト::{試験の直置きか, 試験ファイルの直置きを検査する};

#[test]
fn クレートのtests直下にrsファイルを置くと違反になる() {
    assert!(試験の直置きか(Path::new("crates/editor_server/tests/music_routes.rs")));
    assert_eq!(試験ファイルの直置きを検査する(Path::new("crates/editor_server/tests/music_routes.rs")).len(), 1);
}
