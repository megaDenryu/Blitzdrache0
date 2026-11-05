//! 記録の原文の見出しの下の Markdown の表を、1行ずつ欄へ分けて読む。表の外の文は読まない。
//! 表の最初の2行(欄の名前の行と区切りの行)は記録でないので飛ばす。行末の CR と各欄の前後の空白は落とす。

use super::error::記録の行の読み取りError;

pub(super) struct 表の行 {
    pub(super) 行番号: usize,
    pub(super) 欄一覧: Vec<String>,
}

/// 見出し `## 〈見出し〉` の下の最初の表の、記録の行。見出しが無ければ無しである。
pub(super) fn 見出しの下の表の行を集める(原文: &str, 見出し: &str) -> Option<Vec<表の行>> {
    let 見出しの行 = format!("## {見出し}");
    let mut 続き = 原文.lines().enumerate().skip_while(|(_, 行)| 行.trim() != 見出しの行);
    続き.next()?;
    let 表 = 続き.take_while(|(_, 行)| !行.trim_start().starts_with('#')).skip_while(|(_, 行)| !表の行か(行)).take_while(|(_, 行)| 表の行か(行)).skip(2);
    Some(表.map(|(添字, 行)| 表の行 { 行番号: 添字 + 1, 欄一覧: 欄へ分ける(行) }).collect())
}

/// 欄を数として読む。読めなければ、欄の名前と読めなかった文字列を言う。
pub(super) fn 欄を数として読む(列: &'static str, 欄: &str) -> Result<usize, 記録の行の読み取りError> {
    欄.parse().map_err(|_| 記録の行の読み取りError::数として読めない { 列, 欄: 欄.to_string() })
}

fn 表の行か(行: &str) -> bool {
    行.trim_start().starts_with('|')
}

fn 欄へ分ける(行: &str) -> Vec<String> {
    let 中身 = 行.trim();
    let 中身 = 中身.strip_prefix('|').unwrap_or(中身);
    let 中身 = 中身.strip_suffix('|').unwrap_or(中身);
    中身.split('|').map(|欄| 欄.trim().to_string()).collect()
}
