//! 置き場の外の試験とは、守る試験の置き場(`テストツール`)の外にある試験の関数(`#[test]` と `#[tokio::test]` の属性を持つ関数)のことである。
//! 受け取るのはパスと原文、返すのは置き場の外の試験の位置の並びである。コメントと文字列リテラルの中の属性は数えない。
//! 参照: CLAUDE.md「テストの方針」

use std::path::{Path, PathBuf};

use crate::conform::原文の字句解析::{字句の区分, 字句へ分ける};
use crate::conform::試験のファイル::守る試験の置き場の下か;

const 試験の属性の書き出し一覧: [&str; 2] = ["#[test]", "#[tokio::test"];
const 足場の試験のファイル名の末尾: &str = "足場tests";

pub struct 置き場の外の試験の位置 {
    パス: PathBuf,
    行番号: usize,
}

impl 置き場の外の試験の位置 {
    pub fn new(パス: PathBuf, 行番号: usize) -> Self {
        Self { パス, 行番号 }
    }

    pub fn パス(&self) -> &Path {
        &self.パス
    }

    pub fn 行番号(&self) -> usize {
        self.行番号
    }

    /// ファイル名の拡張子を除いた名前が `足場tests` で終わるファイルの試験か。
    pub fn 足場の試験の消し忘れか(&self) -> bool {
        self.パス.file_stem().and_then(|名前| 名前.to_str()).is_some_and(|名前| 名前.ends_with(足場の試験のファイル名の末尾))
    }
}

/// 原文の中の置き場の外の試験を、現れた順に集める。パスが守る試験の置き場の下なら、試験があっても空である。
pub fn find置き場の外の試験(パス: &Path, 原文: &str) -> Vec<置き場の外の試験の位置> {
    if 守る試験の置き場の下か(パス) {
        return Vec::new();
    }
    let mut 位置一覧 = Vec::new();
    for 断片 in 字句へ分ける(原文).into_iter().filter(|断片| 断片.区分 == 字句の区分::コード) {
        for (行の添字, 行) in 断片.中身.split('\n').enumerate() {
            let 件数: usize = 試験の属性の書き出し一覧.iter().map(|書き出し| 行.matches(書き出し).count()).sum();
            位置一覧.extend((0..件数).map(|_| 置き場の外の試験の位置::new(パス.to_path_buf(), 断片.開始行 + 行の添字)));
        }
    }
    位置一覧
}
