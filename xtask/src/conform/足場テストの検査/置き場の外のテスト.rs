//! 置き場の外のテストとは、回帰テストの置き場(`src/テストツール/`)の外にあるテストの関数(`#[test]` と `#[tokio::test]` の属性を持つ関数)のことである。
//! 受け取るのはパスと原文、返すのは置き場の外のテストの位置の並びである。コメントと文字列リテラルの中の属性は数えない。
//! 参照: CLAUDE.md「テストの方針」

use std::path::{Path, PathBuf};

use super::クレートの名前def::クレートの名前;
use crate::conform::violation::違反;
use crate::conform::原文の字句解析::{字句の区分, 字句へ分ける};
use crate::conform::試験のファイル::回帰テストの置き場の下か;

const テストの属性の書き出し一覧: [&str; 2] = ["#[test]", "#[tokio::test"];
const 足場テストのファイル名の末尾: &str = "足場tests";

pub struct 置き場の外のテストの位置 {
    パス: PathBuf,
    行番号: usize,
}

impl 置き場の外のテストの位置 {
    pub fn new(パス: PathBuf, 行番号: usize) -> Self {
        Self { パス, 行番号 }
    }

    /// このテストが属するクレート。`crates/<名前>/` と `xtask/` の外のパスなら無い。
    pub fn 所属のクレート(&self) -> Option<クレートの名前> {
        クレートの名前::fromソースのパス(&self.パス)
    }

    /// ファイル名の拡張子を除いた名前が `足場tests` で終わるファイルのテストか。
    pub fn 足場テストの消し忘れか(&self) -> bool {
        self.パス.file_stem().and_then(|名前| 名前.to_str()).is_some_and(|名前| 名前.ends_with(足場テストのファイル名の末尾))
    }

    pub(super) fn 違反へ写す(&self, 説明: &str) -> 違反 {
        違反::行単位(self.パス.clone(), self.行番号, 説明.to_string())
    }
}

/// 置き場の外のテストの位置を、足場テストの消し忘れとそれ以外に1回の走査で分けて持つ一覧。
pub struct 置き場の外のテストの位置一覧 {
    消し忘れ: Vec<置き場の外のテストの位置>,
    その他: Vec<置き場の外のテストの位置>,
}

impl 置き場の外のテストの位置一覧 {
    pub fn from位置(位置一覧: Vec<置き場の外のテストの位置>) -> Self {
        let (消し忘れ, その他) = 位置一覧.into_iter().partition(置き場の外のテストの位置::足場テストの消し忘れか);
        Self { 消し忘れ, その他 }
    }

    pub fn 消し忘れの件数(&self) -> usize {
        self.消し忘れ.len()
    }

    /// 足場テストの消し忘れを1件ごとの違反にする。台帳には載らない。
    pub fn 足場テストの違反一覧(&self) -> Vec<違反> {
        self.消し忘れ.iter().map(|位置| 位置.違反へ写す("足場テストの消し忘れ")).collect()
    }

    /// 足場テストでない置き場の外のテスト。台帳との照合が数える。
    pub fn 足場でないテスト(self) -> Vec<置き場の外のテストの位置> {
        self.その他
    }
}

/// 原文の中の置き場の外のテストを、現れた順に集める。パスが回帰テストの置き場の下なら、テストがあっても空である。
pub fn find置き場の外のテスト(パス: &Path, 原文: &str) -> Vec<置き場の外のテストの位置> {
    if 回帰テストの置き場の下か(パス) {
        return Vec::new();
    }
    let mut 位置一覧 = Vec::new();
    for 断片 in 字句へ分ける(原文).into_iter().filter(|断片| 断片.区分 == 字句の区分::コード) {
        for (行の添字, 行) in 断片.中身.split('\n').enumerate() {
            let 件数: usize = テストの属性の書き出し一覧.iter().map(|書き出し| 行.matches(書き出し).count()).sum();
            位置一覧.extend((0..件数).map(|_| 置き場の外のテストの位置::new(パス.to_path_buf(), 断片.開始行 + 行の添字)));
        }
    }
    位置一覧
}
