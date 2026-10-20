//! 台帳tests が使う計測の組み立て補助。照合の規則のテストは `テストツール/仕様/規約の検査/型の分量の台帳の照合.rs` が見る。

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::型の分量::{型の所在, 宣言の分量, 所在に現れた宣言List};

use super::型計測;

pub(super) fn 計測(定義ファイル: &str, 型名: &str, 実装ファイル数: usize, 分量: 宣言の分量, メソッド総数: usize) -> 型計測 {
    型計測 {
        所在: 型の所在::from走査したファイル(Path::new(定義ファイル), 型名),
        宣言: 所在に現れた宣言List::fromただ1つの定義(分量),
        実装ファイル一覧: (0..実装ファイル数).map(|番号| PathBuf::from(format!("{番号}"))).collect::<BTreeSet<PathBuf>>(),
        メソッド総数,
    }
}
