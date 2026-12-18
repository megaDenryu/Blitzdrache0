//! @contract @external @purpose @see 統合テストディレクトリの検査。クレートの`tests/`の直下に`.rs`ファイルを置くことを禁じ、
//! 分割の単位をフォルダ(`tests/<名前>/main.rs` + `mod`の列)にすることを強制する。
//!
//! Cargoは`tests/`の直下の`.rs`ファイル1つを、独立した実行ファイル1本として組み立てる。
//! 実行ファイル1本ごとに、その実行ファイルが使う依存クレートすべてぶんのデバッグ情報が付くため、
//! 実装者がファイルを責務で分けるほど実行ファイルの本数が増え、デバッグ情報の総量も増える。ここだけ分割のビルドの費用が他と違う。
//! 参照: `.claude/規約/コード/分割.md` の「ファイル・関数の分割」。

use std::path::Path;

use super::violation::違反;

/// @explain クレートの`tests/`の直下に置いた`.rs`ファイルか。フォルダの下へ置いたテストは対象外である。
pub fn テストの直置きか(パス: &Path) -> bool {
    let 部分一覧: Vec<&str> = パス.components().filter_map(|部分| 部分.as_os_str().to_str()).collect();
    let Some(起点) = 部分一覧.iter().position(|部分| *部分 == "crates") else {
        return false;
    };
    部分一覧.len() == 起点 + 4 && 部分一覧[起点 + 2] == "tests" && パス.extension().and_then(|拡張子| 拡張子.to_str()) == Some("rs")
}

pub fn テストファイルの直置きを検査する(パス: &Path) -> Vec<違反> {
    if テストの直置きか(パス) {
        vec![違反::ファイル単位(
            パス.to_path_buf(),
            "tests/の直下の.rsファイルは実行ファイル1本になる。tests/<名前>/main.rsのフォルダ形式へ移す".to_string(),
        )]
    } else {
        Vec::new()
    }
}
