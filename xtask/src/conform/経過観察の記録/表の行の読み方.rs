//! @explain @contract @purpose 記録の原文の見出しの下の Markdown の表を、1行ずつ欄へ分けて読む。表の外の文は読まない。
//! 見出し `## 〈見出し〉` から次の `## ` で始まる行までの `|` で始まる行は全部が表の行であり、途中の空行や文で読むのをやめない。
//! 節を切り替えるのは `## ` で始まる行だけである。`###` 以下の見出しは節を区切らず、その後ろの `|` の行も同じ節の表の行として読む。小見出しの後ろに別の表を書くと、その欄の名前の行が記録の行として読まれ、列の数か数の欄で読めない行の違反になる。
//! 最初の行を欄の名前の行、次の行を区切りの行として確かめ、残りを記録の行にする。行末の CR と各欄の前後の空白は落とす。

use super::error::{記録の行のparseError, 記録の表のparseError};

pub(super) struct 表の行 {
    pub(super) 行番号: usize,
    pub(super) 欄list: Vec<String>,
}

/// @explain 見出し `## 〈見出し〉` の下の表を読み、記録の行を返す。見出しが無いとき、欄の名前の行が期待と違うとき、区切りの行が無いときは、読めない理由を返す。
pub(super) fn try_parse原文の見出しの下の表(原文: &str, 見出し: &str, 欄の名前: &[&str]) -> Result<Vec<表の行>, 記録の表のparseError> {
    let 見出しの行 = format!("## {見出し}");
    let mut 見出しがあるか = false;
    let mut 節の中か = false;
    let mut 表の行list = Vec::new();
    for (添字, 行) in 原文.lines().enumerate() {
        if 行.trim_start().starts_with("## ") {
            節の中か = 行.trim() == 見出しの行;
            見出しがあるか |= 節の中か;
        } else if 節の中か && 表の行か(行) {
            let 欄list = 欄へ分ける(行);
            表の行list.push(表の行 { 行番号: 添字 + 1, 欄list });
        }
    }
    if !見出しがあるか {
        return Err(記録の表のparseError::見出しが無い { 見出し: 見出し.to_string() });
    }
    check欄の名前と区切りの行(表の行list, 見出し, 欄の名前)
}

/// @explain 欄を数として読む。読めなければ、欄の名前と読めなかった文字列を言う。
pub(super) fn try_parse欄(列: &'static str, 欄: &str) -> Result<usize, 記録の行のparseError> {
    欄.parse().map_err(|_| 記録の行のparseError::数として読めない { 列, 欄: 欄.to_string() })
}

/// @explain 先頭の2行が欄の名前の行と区切りの行であることを確かめ、その後ろを記録の行として返す。
fn check欄の名前と区切りの行(表の行list: Vec<表の行>, 見出し: &str, 欄の名前: &[&str]) -> Result<Vec<表の行>, 記録の表のparseError> {
    let mut 続き = 表の行list.into_iter();
    let 欄の名前の行 = 続き.next().ok_or_else(|| 記録の表のparseError::欄の名前の行が無い { 見出し: 見出し.to_string() })?;
    if !欄の名前の行.欄list.iter().map(String::as_str).eq(欄の名前.iter().copied()) {
        return Err(記録の表のparseError::欄の名前の行が違う {
            行番号: 欄の名前の行.行番号,
            期待: 欄の名前.join(" | "),
            実際: 欄の名前の行.欄list.join(" | "),
        });
    }
    match 続き.next() {
        Some(区切りの行) if 区切りの行か(&区切りの行.欄list, 欄の名前.len()) => Ok(続き.collect()),
        Some(区切りの行) => Err(記録の表のparseError::区切りの行が無い { 行番号: 区切りの行.行番号 }),
        None => Err(記録の表のparseError::区切りの行が無い { 行番号: 欄の名前の行.行番号 }),
    }
}

fn 表の行か(行: &str) -> bool {
    行.trim_start().starts_with('|')
}

/// @explain 区切りの行か。欄の数が欄の名前の行と同じで、どの欄も `-` と `:` だけでできている。
fn 区切りの行か(欄list: &[String], 欄の数: usize) -> bool {
    欄list.len() == 欄の数 && 欄list.iter().all(|欄| !欄.is_empty() && 欄.chars().all(|文字| 文字 == '-' || 文字 == ':'))
}

fn 欄へ分ける(行: &str) -> Vec<String> {
    let 中身 = 行.trim();
    let 中身 = 中身.strip_prefix('|').unwrap_or(中身);
    let 中身 = 中身.strip_suffix('|').unwrap_or(中身);
    中身.split('|').map(|欄| 欄.trim().to_string()).collect()
}
