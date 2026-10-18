//! テストの側のファイルかの判定の持ち主。受け取るのはパスまたは名前、返すのはテストと例のためのファイルかどうかである。
//!
//! テストの側の判定を使う検査(不正なallow・親の型を丸ごと受け取る自由関数・ファイル名らしい文字列の重複・パスの組み立て)は、判定をここから一方向に使う。
//! テストの中で作る名前と補助の関数は、本番の正本も本番の構造も持たないため、検査から外す。
//! 参照: `_doc/設計/テストの規則と検査の実装の設計.md`「1. 持ち主」

use std::path::{Component, Path};

// 回帰テストの置き場の名前。クレートの`src/テストツール/`の下と、その下の`mod`の宣言を持つ`src/テストツール.rs`は、回帰テストだけを収める。参照: CLAUDE.md「テストの方針」
const 回帰テストの置き場の名前: &str = "テストツール";
const ソースの置き場の名前: &str = "src";
const 回帰テストの種類の名前一覧: [&str; 7] = ["仕様", "法則", "往復", "決定性", "絵", "性能", "契約"];

// テストだけを収めたファイルの名前の末尾。英語の名前の`_tests.rs`、日本語の名前の`〜の試験.rs`、テストの準備だけを収めた`〜test準備.rs`の3つである。
// 日本語の側を認めるのは、`_tests.rs`を日本語の名前へ改めたファイルが、名前を変えただけでテストの外として扱われないためである。
// 日本語の名前へ英語1語の接尾辞として付ける`tests`(`カメラの操作意図tests.rs`)は、直前が日本語の文字か数字であるものだけを認め、英語の語の末尾が`tests`になる名前(`contests.rs`)をテストとみなさない。
// 数字を認めるのは、日本語の名前が数字で終わること(`坂の細分16tests.rs`)が普通にあるためである。
const テストのファイル名の末尾一覧: [&str; 3] = ["_tests.rs", "の試験.rs", "test準備.rs"];
const 日本語の名前に付くテストの接尾辞: &str = "tests";

// 型の名前の末尾の役割の語。型の名前を小文字にしたファイル名(`登録した道具listtests`)では、`tests`の直前にこの語が来る。
const 型の名前の末尾の役割の語一覧: [&str; 4] = ["list", "set", "map", "kind"];

/// パスが回帰テストの置き場の下か。`src/テストツール.rs`と`src/テストツール/<種類>.rs`と`src/テストツール/<種類>/`の下だけが置き場である(`<種類>`は7つの種類の名前)。種類に入っていない`src/テストツール/`の下と、`src`の奥や`tests`の下の`テストツール`は置き場ではない。
pub fn 回帰テストの置き場の下か(パス: &Path) -> bool {
    let 部品一覧: Vec<&str> = パス.components().filter_map(|部品| if let Component::Normal(名前) = 部品 { 名前.to_str() } else { None }).collect();
    部品一覧.iter().enumerate().filter(|(_, 部品)| **部品 == ソースの置き場の名前).any(|(位置, _)| match &部品一覧[位置 + 1..] {
        [宣言のファイル] => 宣言のファイル.strip_suffix(".rs") == Some(回帰テストの置き場の名前),
        [置き場, 種類のファイル] => *置き場 == 回帰テストの置き場の名前 && 種類のファイル.strip_suffix(".rs").is_some_and(回帰テストの種類か),
        [置き場, 種類, ..] => *置き場 == 回帰テストの置き場の名前 && 回帰テストの種類か(種類),
        [] => false,
    })
}

fn 回帰テストの種類か(名前: &str) -> bool {
    回帰テストの種類の名前一覧.contains(&名前)
}

// 拡張子を除いた名前が、日本語の文字か数字の直後に`tests`を付けた形(`建物tests`・`坂の細分16tests`)か、日本語の型の名前に役割の語と`tests`を付けた形(`登録した道具listtests`)かを見分ける。ファイル名とディレクトリ名の両方の判定が使う。
fn 日本語の名前にtestsを付けたか(拡張子を除いた名前: &str) -> bool {
    let Some(前) = 拡張子を除いた名前.strip_suffix(日本語の名前に付くテストの接尾辞) else {
        return false;
    };
    let 役割の語を除いた前 = 型の名前の末尾の役割の語一覧.iter().find_map(|語| 前.strip_suffix(語)).unwrap_or(前);
    役割の語を除いた前.chars().last().is_some_and(|文字| !文字.is_ascii() || 文字.is_ascii_digit())
}

fn 試験のファイル名か(名前: &str) -> bool {
    let 末尾でテストか = テストのファイル名の末尾一覧.iter().any(|末尾| 名前.ends_with(末尾));
    末尾でテストか || 名前.strip_suffix(".rs").is_some_and(日本語の名前にtestsを付けたか)
}

/// テストだけを収めたディレクトリの名前か。`tests`と、英語の名前の`〜_tests`と、日本語の名前に`tests`を付けた`〜tests`(`建物tests`)をテストのディレクトリとみなし、英語の語の末尾が`tests`になる名前(`contests`)はみなさない。
pub fn 試験のディレクトリ名か(名前: &str) -> bool {
    名前 == "tests" || 名前.ends_with("_tests") || 日本語の名前にtestsを付けたか(名前)
}

/// パスがテストと例のためのファイルか。`tests`・`examples`のディレクトリの下と、テストのファイル名と、回帰テストの置き場の下をみなす。
pub fn パスがテストまたは例か(パス: &Path) -> bool {
    let ディレクトリで許容されるか = パス.components().any(|部品| matches!(部品, Component::Normal(名前) if 名前 == "tests" || 名前 == "examples"));
    let ファイル名で許容されるか = パス.file_name().and_then(|名前| 名前.to_str()).is_some_and(試験のファイル名か);
    ディレクトリで許容されるか || ファイル名で許容されるか || 回帰テストの置き場の下か(パス)
}

/// テストのディレクトリ(`tests`・`examples`・回帰テストの置き場の`テストツール`)の下のファイルと`テストツール.rs`と`_tests.rs`と`〜の試験.rs`と`〜tests.rs`と`〜test準備.rs`に加えて、モジュールのテストだけを収めた`tests.rs`もテストのためのファイルとみなす。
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
