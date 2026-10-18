//! 不正allow検査: unwrap_used等のlint緩和を、テスト以外で使っていないか確認する。
//! 注意: 検出パターンの文字列をこのファイルに連続して書くと、conformが自分自身を
//! 違反として検出してしまうため、分割リテラルの連結で回避する。

use std::path::Path;

use super::violation::違反;
use super::試験のファイル::パスがテストまたは例か;

const 検出パターン一覧: [&str; 3] = [concat!("allow(clippy::unwrap_us", "ed"), concat!("allow(clippy::expect_us", "ed"), concat!("allow(clippy::as_conversio", "ns")];

pub fn 不正allowを含むか(行: &str) -> Option<&'static str> {
    検出パターン一覧.iter().find(|パターン| 行.contains(*パターン)).copied()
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
