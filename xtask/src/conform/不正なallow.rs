//! @explain @purpose 不正allow検査: unwrap_used等のlint緩和を、テスト以外で使っていないか確認する。
//! 注意: 検出パターンの文字列をこのファイルに連続して書くと、conformが自分自身を
//! 違反として検出してしまうため、分割リテラルの連結で回避する。

use std::path::Path;

use super::violation::違反;
use super::テストのファイル::パスがテストまたは例か;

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
