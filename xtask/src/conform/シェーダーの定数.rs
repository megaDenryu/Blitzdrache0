//! @purpose @coupled 正本とコピーが同じ値を持つべき定数の突き合わせ。コピーの多くはslangにあり、クレートの依存の決まりのために
//! 値を持ち直したxtask自身の定数と、クレート同士で同じ値を約束している定数も対象に含む。
//! 受け取るのは無し(対象の組は表が持つ)、返すのは値が食い違った組の違反一覧である。
//!
//! 正本とコピーはコメントでしか結ばれておらず、片方だけを直した食い違いは走らせても絵に出ない。
//! とりわけ「CPUは型付きエラー、GPUは異常値」という同じ境界を両側が持つ定数は、値がずれると
//! 検出の境界そのものがずれるため、GPUとCPUの一致検査でも捉えられない。ここが機械的に見る。
//! 値は数か文字列のどちらかとして読む。文字列は、xtask が別のプログラムへ渡す起動の引数の語のように、読む側と渡す側が同じ字の並びを約束している定数に使う。

#[path = "シェーダーの定数/table.rs"]
mod table;

use super::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use std::fmt;
use std::path::{Path, PathBuf};

use super::error::規約検査Error;
use super::violation::違反;

pub fn try_全定数を検査する(読み手: &リポジトリの中のソースの読み手) -> Result<Vec<違反>, 規約検査Error> {
    let mut 違反一覧 = Vec::new();
    for 組 in table::領域一覧.iter().copied().flatten() {
        let 正本 = try_値を読む(読み手, 組.正本パス, 組.正本の前置き)?;
        let コピー = try_値を読む(読み手, 組.コピーのパス, 組.コピーの前置き)?;
        if 正本 != コピー {
            違反一覧.push(違反::ファイル単位(
                PathBuf::from(組.コピーのパス),
                format!("{}のコピーが正本と食い違う(正本{正本}・コピー{コピー}・正本は{})", 組.コピーの前置き.trim(), 組.正本パス),
            ));
        }
    }
    Ok(違反一覧)
}

/// @explain 正本とコピーから読んだ定数の値。数と文字列を比べた組は、値が食い違ったものとして報告する。
#[derive(Debug, PartialEq)]
enum 定数の値 {
    数(f64),
    文字列(String),
}

impl fmt::Display for 定数の値 {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::数(数) => write!(書き手, "{数}"),
            Self::文字列(文字列) => write!(書き手, "\"{文字列}\""),
        }
    }
}

/// @explain @purpose 前置きで始まる行を1本見つけ、引用符で始まるなら次の引用符までを文字列として、そうでなければセミコロンまでを数として読む。
/// 見つからない場合を違反でなく失敗として扱うのは、宣言の消失を「一致した」と読み替えないためである。
/// 文字列は逃がし記号を解かずに読む。突き合わせる文字列の定数が、逃がし記号も引用符も含まない語だけであるためである。
fn try_値を読む(読み手: &リポジトリの中のソースの読み手, パス: &'static str, 前置き: &'static str) -> Result<定数の値, 規約検査Error> {
    let 内容 = 読み手.try_読む(Path::new(パス))?;
    let 行 = 内容.lines().find(|行| 行.trim_start().starts_with(前置き)).ok_or(規約検査Error::定数の宣言が無い { パス, 前置き })?;
    let 値の表記 = 行.trim_start().trim_start_matches(前置き).trim_start();
    if let Some(引用符の後) = 値の表記.strip_prefix('"') {
        let 文字列 = 引用符の後.split_once('"').map(|(中身, _)| 中身).ok_or(規約検査Error::定数の文字列が閉じていない { パス, 前置き })?;
        return Ok(定数の値::文字列(文字列.to_string()));
    }
    let 数値 = 値の表記.split(';').next().unwrap_or("").trim();
    try_数値を読む(数値).map(定数の値::数).map_err(|誤り| 規約検査Error::定数の値を数として読めない {
        パス, 前置き, 文字列: 数値.to_string(), 誤り
    })
}

/// @purpose 数の表記と、`1.0 / 60.0`のような2つの数の商を読む。商を許すのは、基本刻みのように分数で書くのが正本の自然な表記である
/// 定数を、コピーと突き合わせるためだけに小数へ書き直させないためである。
fn try_数値を読む(文字列: &str) -> Result<f64, std::num::ParseFloatError> {
    match 文字列.split_once('/') {
        Some((分子, 分母)) => Ok(分子.trim().parse::<f64>()? / 分母.trim().parse::<f64>()?),
        None => 文字列.parse::<f64>(),
    }
}
