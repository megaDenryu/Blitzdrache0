//! 試験と例のためのファイルかの判定。受け取るのはパス、返すのは試験と例のためのファイルかどうかである。
//!
//! 2つの検査(ファイル名らしい文字列の重複・親の型を丸ごと受け取る自由関数)が同じ範囲を外すため、
//! 判定をここ1箇所に置く。試験の中で作る名前と補助の関数は、本番の正本も本番の構造も持たない。

use std::path::{Component, Path};

use super::不正なallow::パスがテストまたは例か;

// 守る試験の置き場の名前。クレートの`src/テストツール/`の下と、その下の`mod`の宣言を持つ`テストツール.rs`は、守る試験だけを収める。参照: CLAUDE.md「テストの方針」
const 守る試験の置き場の名前: &str = "テストツール";

/// パスが守る試験の置き場の下か。パスの部品に`テストツール`を含むか、ファイル名が`テストツール.rs`ならば、守る試験の置き場の下である。
pub fn 守る試験の置き場の下か(パス: &Path) -> bool {
    let 部品に含むか = パス.components().any(|部品| matches!(部品, Component::Normal(名前) if 名前 == 守る試験の置き場の名前));
    部品に含むか || パス.file_name().and_then(|名前| 名前.to_str()).is_some_and(|名前| 名前.strip_suffix(".rs") == Some(守る試験の置き場の名前))
}

/// 試験のディレクトリ(`tests`・`examples`・守る試験の置き場の`テストツール`)の下のファイルと`テストツール.rs`と`_tests.rs`と`〜の試験.rs`と`〜tests.rs`と`〜test準備.rs`に加えて、モジュールの試験だけを収めた`tests.rs`も試験のためのファイルとみなす。
pub fn 試験のためのファイルか(パス: &Path) -> bool {
    パスがテストまたは例か(パス) || パス.file_name().is_some_and(|名前| 名前 == "tests.rs")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 試験のためのファイルを見分ける() {
        assert!(試験のためのファイルか(Path::new("xtask/src/conform/親の型を丸ごと受け取る自由関数/親の型を丸ごと受け取る自由関数tests.rs")));
        assert!(試験のためのファイルか(Path::new("crates/blitz_render/src/renderer/origin_tests.rs")));
        assert!(試験のためのファイルか(Path::new("xtask/src/設計関係のモデル/設計関係の抽出/表記が名指す型tests.rs")));
        assert!(試験のためのファイルか(Path::new("crates/editor_server/tests/common/mod.rs")));
        assert!(試験のためのファイルか(Path::new("crates/blitz_app/src/input/カメラの操作意図tests.rs")));
        assert!(試験のためのファイルか(Path::new("crates/blitz_app/src/app/建物test準備.rs")));
        assert!(試験のためのファイルか(Path::new("crates/blitz_editor/src/道具の層/登録した道具listtests.rs")));
        assert!(!試験のためのファイルか(Path::new("crates/blitz_editor/src/道具の層/playlisttests.rs")));
        assert!(!試験のためのファイルか(Path::new("crates/blitz_app/src/app.rs")));
        assert!(!試験のためのファイルか(Path::new("crates/blitz_app/src/app/建物def.rs")));
    }
}
