//! 不正allow検査: unwrap_used等のlint緩和を、テスト以外で使っていないか確認する。
//! 注意: 検出パターンの文字列をこのファイルに連続して書くと、conformが自分自身を
//! 違反として検出してしまうため、分割リテラルの連結で回避する。

use std::path::{Component, Path};

use super::violation::違反;

const 検出パターン一覧: [&str; 3] = [concat!("allow(clippy::unwrap_us", "ed"), concat!("allow(clippy::expect_us", "ed"), concat!("allow(clippy::as_conversio", "ns")];

pub fn 不正allowを含むか(行: &str) -> Option<&'static str> {
    検出パターン一覧.iter().find(|パターン| 行.contains(*パターン)).copied()
}

// 試験だけを収めたファイルの名前の末尾。英語の名前の`_tests.rs`、日本語の名前の`〜の試験.rs`、試験の準備だけを収めた`〜test準備.rs`の3つである。
// 日本語の側を認めるのは、`_tests.rs`を日本語の名前へ改めたファイルが、名前を変えただけで試験の外として扱われないためである。
// 日本語の名前へ英語1語の接尾辞として付ける`tests`(`カメラの操作意図tests.rs`)は、直前が日本語の文字か数字であるものだけを認め、英語の語の末尾が`tests`になる名前(`contests.rs`)を試験とみなさない。
// 数字を認めるのは、日本語の名前が数字で終わること(`坂の細分16tests.rs`)が普通にあるためである。
const 試験のファイル名の末尾一覧: [&str; 3] = ["_tests.rs", "の試験.rs", "test準備.rs"];
const 日本語の名前に付く試験の接尾辞: &str = "tests";

// 型の名前の末尾の役割の語。型の名前を小文字にしたファイル名(`登録した道具listtests`)では、`tests`の直前にこの語が来る。
const 型の名前の末尾の役割の語一覧: [&str; 4] = ["list", "set", "map", "kind"];

// 拡張子を除いた名前が、日本語の文字か数字の直後に`tests`を付けた形(`建物tests`・`坂の細分16tests`)か、日本語の型の名前に役割の語と`tests`を付けた形(`登録した道具listtests`)かを見分ける。ファイル名とディレクトリ名の両方の判定が使う。
fn 日本語の名前にtestsを付けたか(拡張子を除いた名前: &str) -> bool {
    let Some(前) = 拡張子を除いた名前.strip_suffix(日本語の名前に付く試験の接尾辞) else {
        return false;
    };
    let 役割の語を除いた前 = 型の名前の末尾の役割の語一覧.iter().find_map(|語| 前.strip_suffix(語)).unwrap_or(前);
    役割の語を除いた前.chars().last().is_some_and(|文字| !文字.is_ascii() || 文字.is_ascii_digit())
}

fn 試験のファイル名か(名前: &str) -> bool {
    let 末尾で試験か = 試験のファイル名の末尾一覧.iter().any(|末尾| 名前.ends_with(末尾));
    末尾で試験か || 名前.strip_suffix(".rs").is_some_and(日本語の名前にtestsを付けたか)
}

// 試験だけを収めたディレクトリの名前か。`tests`と、英語の名前の`〜_tests`と、日本語の名前に`tests`を付けた`〜tests`(`建物tests`)を試験のディレクトリとみなし、英語の語の末尾が`tests`になる名前(`contests`)はみなさない。
pub fn 試験のディレクトリ名か(名前: &str) -> bool {
    名前 == "tests" || 名前.ends_with("_tests") || 日本語の名前にtestsを付けたか(名前)
}

// 守る試験の置き場の名前。クレートの`src/テストツール/`の下と、その下の`mod`の宣言を持つ`テストツール.rs`は、守る試験だけを収める。参照: CLAUDE.md「試験の方針」
const 守る試験の置き場の名前: &str = "テストツール";

pub fn パスがテストまたは例か(パス: &Path) -> bool {
    let ディレクトリで許容されるか = パス.components().any(|部品| matches!(部品, Component::Normal(名前) if 名前 == "tests" || 名前 == "examples" || 名前 == 守る試験の置き場の名前));
    let ファイル名で許容されるか = パス
        .file_name()
        .and_then(|名前| 名前.to_str())
        .is_some_and(|名前| 試験のファイル名か(名前) || 名前.strip_suffix(".rs") == Some(守る試験の置き場の名前));
    ディレクトリで許容されるか || ファイル名で許容されるか
}

pub fn 不正なallowの緩和を検査する(パス: &Path, 内容: &str) -> Vec<違反> {
    let パスが許容されるか = パスがテストまたは例か(パス);
    let mut cfg_testを見た = false;
    let mut 違反一覧 = Vec::new();
    for (行番号, 行) in 内容.lines().enumerate() {
        let 許容されるか = パスが許容されるか || cfg_testを見た;
        if let Some(パターン) = 不正allowを含むか(行).filter(|_| !許容されるか) {
            違反一覧.push(違反::行単位(パス.to_path_buf(), 行番号 + 1, format!("不正なallow({パターン})")));
        }
        if 行.contains("cfg(test)") {
            cfg_testを見た = true;
        }
    }
    違反一覧
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn 前にcfg_testがあれば許容する() {
        let 内容 = "#[cfg(test)]\n#[allow(clippy::unwrap_used)]\nfn f() {}";
        assert!(不正なallowの緩和を検査する(Path::new("src/x.rs"), 内容).is_empty());
    }

    #[test]
    fn cfg_testが無ければ違反() {
        let 内容 = "#![allow(clippy::unwrap_used)]";
        assert_eq!(不正なallowの緩和を検査する(Path::new("src/x.rs"), 内容).len(), 1);
    }

    #[test]
    fn testsディレクトリなら許容する() {
        let 内容 = "#![allow(clippy::expect_used)]";
        assert!(不正なallowの緩和を検査する(Path::new("crates/foo/tests/x.rs"), 内容).is_empty());
    }

    #[test]
    fn _testsで終わるファイル名なら許容する() {
        let 内容 = "#![allow(clippy::expect_used)]";
        assert!(不正なallowの緩和を検査する(Path::new("crates/foo/barrier_derivation/barrier_derivation_tests.rs"), 内容).is_empty());
    }

    #[test]
    fn の試験で終わるファイル名なら許容する() {
        let 内容 = "#![allow(clippy::unwrap_used)]";
        assert!(不正なallowの緩和を検査する(Path::new("crates/blitz_app/src/世界実行def/刻み結果tests.rs"), 内容).is_empty());
    }

    #[test]
    fn 日本語の名前にtestsかtest準備を付けたファイル名なら許容する() {
        let 内容 = "#![allow(clippy::unwrap_used)]";
        for パス in ["crates/blitz_app/src/input/カメラの操作意図tests.rs", "crates/foo/src/建物tests.rs", "crates/foo/src/建物test準備.rs"] {
            assert!(不正なallowの緩和を検査する(Path::new(パス), 内容).is_empty(), "{パス}");
        }
    }

    #[test]
    fn 数字で終わる日本語の名前にtestsを付けたファイル名なら許容する() {
        let 内容 = "#![allow(clippy::unwrap_used)]";
        assert!(不正なallowの緩和を検査する(Path::new("crates/blitz_sim/src/contact/scene/坂の細分16tests.rs"), 内容).is_empty());
    }

    // 反証: 型の定義のファイル(`〜def.rs`)と、英語の語の末尾が`tests`になるだけのファイルを試験とみなすと、本番のファイルの緩和が試験の名目で通る。
    #[test]
    fn defのファイルと英語の語の末尾のtestsは違反() {
        let 内容 = "#![allow(clippy::unwrap_used)]";
        for パス in ["crates/foo/src/建物def.rs", "crates/foo/src/試験def.rs", "crates/foo/src/contests.rs", "crates/foo/src/建物tests_helper.rs"] {
            assert_eq!(不正なallowの緩和を検査する(Path::new(パス), 内容).len(), 1, "{パス}");
        }
    }

    // 反証: 名前の途中に「試験」を含むだけのファイルまで許すと、本番のファイルの緩和が試験の名目で通る。
    #[test]
    fn 試験を名前の途中に含むだけのファイルは違反() {
        let 内容 = "#![allow(clippy::unwrap_used)]";
        for パス in ["crates/foo/src/試験の手順.rs", "crates/foo/src/試験.rs", "crates/foo/src/受理の試験の材料.rs"] {
            assert_eq!(不正なallowの緩和を検査する(Path::new(パス), 内容).len(), 1, "{パス}");
        }
    }
}
