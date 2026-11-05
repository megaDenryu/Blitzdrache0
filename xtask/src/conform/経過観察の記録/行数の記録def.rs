//! 行数の記録とは、行数の段が B 以上のファイルについて、分析して問題が無いと判断した時点の行数を残した表の1行のことである。
//! 表の列はファイル・区分・記録した行数・理由の順である。理由は人が読む文であり、検査は使わない。

use std::path::Path;

use super::error::記録の行の読み取りError;
use super::表の行の読み方::欄を数として読む;
use super::行数の記録の区分def::行数の記録の区分;
use crate::conform::記録の状態def::記録の状態;
use crate::conform::走査した原文の一覧::斜線で揃えたパス;

pub struct 行数の記録 {
    パス: 斜線で揃えたパス,
    区分: 行数の記録の区分,
    記録した行数: usize,
}

impl 行数の記録 {
    pub fn try_from欄(欄一覧: &[String]) -> Result<Self, 記録の行の読み取りError> {
        let [パス, 区分, 行数, _理由] = 欄一覧 else {
            return Err(記録の行の読み取りError::列の数が合わない { 期待: 4, 実際: 欄一覧.len() });
        };
        Ok(Self {
            パス: 斜線で揃えたパス::new(Path::new(パス)),
            区分: 行数の記録の区分::try_from欄(区分)?,
            記録した行数: 欄を数として読む("記録した行数", 行数)?,
        })
    }

    pub const fn パス(&self) -> &斜線で揃えたパス {
        &self.パス
    }

    pub const fn 区分(&self) -> 行数の記録の区分 {
        self.区分
    }

    pub const fn 記録した行数(&self) -> usize {
        self.記録した行数
    }

    /// 今の行数を記録と比べた状態。行数が記録より増えたら記録が切れる。減ったときは何も言わない。
    pub const fn 状態を決める(&self, 数えた行数: usize) -> 記録の状態 {
        if 数えた行数 > self.記録した行数 {
            記録の状態::記録が切れた
        } else {
            記録の状態::経過観察中
        }
    }
}
