//! @explain @contract 読んだ記録とは、経過観察の記録の原文を読んで得た行数の記録のlistと型の分量の記録のmapと、読めなかった行と表の違反の組のことである。
//! 読めなかった行と表は違反として記録のファイルを指し、検査は止めない。読めた行はそのまま使い、読めなかった行の記録は無いものとして扱う。
//! 原文を引数で受ける `parse原文` が、記録を読む工程の入口である。

use std::path::Path;

use super::error::{記録の行のparseError, 記録の表のparseError};
use super::型の分量の記録def::型の分量の記録;
use super::型の分量の記録map::型の分量の記録Map;
use super::行数の記録def::行数の記録;
use super::行数の記録list::行数の記録List;
use super::表の行の読み方::try_parse原文の見出しの下の表;
use crate::conform::violation::違反;

pub struct 読んだ記録 {
    pub 行数の記録list: 行数の記録List,
    pub 型の分量の記録map: 型の分量の記録Map,
    pub 違反list: Vec<違反>,
}

impl 読んだ記録 {
    /// @explain @contract 記録の原文を読む。`記録のファイル` は違反が指すファイルの表記であり、原文の読み取りには使わない。
    pub(super) fn parse原文(記録のファイル: &Path, 原文: &str) -> Self {
        let mut 行数 = 行数の記録List::empty();
        let mut 型の分量 = 型の分量の記録Map::empty();
        let mut 違反list = parse原文の表(記録のファイル, 原文, "行数", &行数の記録::欄の名前, 行数の記録::try_from欄list, |記録| 行数.try_追加する(記録));
        let 型の分量の違反list = parse原文の表(記録のファイル, 原文, "型の分量", &型の分量の記録::欄の名前, 型の分量の記録::try_from欄list, |記録| {
            型の分量.try_追加する(記録)
        });
        違反list.extend(型の分量の違反list);
        Self {
            行数の記録list: 行数,
            型の分量の記録map: 型の分量,
            違反list,
        }
    }
}

/// @explain @contract 見出しの下の表を1行ずつ読み、読めなかった行と追加できなかった行を違反にする。表の形が読める形でないときは、表の記録を1件も読めないので、表そのものへの違反にする。
fn parse原文の表<記録>(
    記録のファイル: &Path, 原文: &str, 見出し: &str, 欄の名前: &[&str], 読む: fn(&[String]) -> Result<記録, 記録の行のparseError>, mut 追加: impl FnMut(記録) -> Result<(), 記録の行のparseError>
) -> Vec<違反> {
    let 行list = match try_parse原文の見出しの下の表(原文, 見出し, 欄の名前) {
        Ok(行list) => 行list,
        Err(誤り) => return vec![表の誤りの違反(記録のファイル, &誤り)],
    };
    let mut 違反list = Vec::new();
    for 行 in 行list {
        if let Err(理由) = 読む(&行.欄list).and_then(&mut 追加) {
            違反list.push(違反::行単位(記録のファイル.to_path_buf(), 行.行番号, 理由.to_string()));
        }
    }
    違反list
}

fn 表の誤りの違反(記録のファイル: &Path, 誤り: &記録の表のparseError) -> 違反 {
    match 誤り.行番号() {
        Some(行番号) => 違反::行単位(記録のファイル.to_path_buf(), 行番号, 誤り.to_string()),
        None => 違反::ファイル単位(記録のファイル.to_path_buf(), 誤り.to_string()),
    }
}
