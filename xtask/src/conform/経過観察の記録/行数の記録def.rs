//! @explain @contract @coupled 行数の記録とは、行数の判定がB判定以上のファイルについて、分析して問題が無いと判断した時点の行数を残した表の1行のことである。
//! 表の列はファイル・区分・記録した行数・理由の順である。理由は人が読む文であり、検査は空でないことだけを確かめる。
//! 今の行数と比べて記録の状態を判定するのは、行数の経過観察である。

use std::path::Path;

use super::error::記録の行のparseError;
use super::表の行の読み方::try_parse欄;
use crate::conform::行数の記録の区分def::行数の記録の区分;
use crate::conform::走査した原文の一覧::斜線で揃えたパス;

pub struct 行数の記録 {
    パス: 斜線で揃えたパス,
    区分: 行数の記録の区分,
    記録した行数: usize,
}

impl 行数の記録 {
    /// @contract 表の欄の名前。設計の列の名前と順に一致する。
    pub(super) const 欄の名前: [&str; 4] = ["ファイル", "区分", "記録した行数", "理由"];

    pub fn try_from欄list(欄list: &[String]) -> Result<Self, 記録の行のparseError> {
        let [パス, 区分, 行数, 理由] = 欄list else {
            return Err(記録の行のparseError::列の数が合わない {
                期待: Self::欄の名前.len(),
                実際: 欄list.len(),
            });
        };
        if 理由.is_empty() {
            return Err(記録の行のparseError::理由が空);
        }
        Ok(Self {
            パス: 斜線で揃えたパス::fromパス(Path::new(パス)),
            区分: try_parse区分の欄(区分)?,
            記録した行数: try_parse欄("記録した行数", 行数)?,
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
}

fn try_parse区分の欄(欄: &str) -> Result<行数の記録の区分, 記録の行のparseError> {
    match 欄 {
        "判定の対象" => Ok(行数の記録の区分::判定の対象),
        "宣言的データリテラル" => Ok(行数の記録の区分::宣言的データリテラル),
        _ => Err(記録の行のparseError::区分が決まった値でない { 欄: 欄.to_string() }),
    }
}
