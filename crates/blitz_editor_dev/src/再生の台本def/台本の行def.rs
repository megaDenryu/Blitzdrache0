//! 台本の行: 再生の台本の1行を解析した、行番号・行の文字列・経過時間・操作の組。行の形は「経過秒 操作 引数」である。
//! 行番号と行の文字列を持つのは、実行した行を標準出力へ出すときと、終える行より後の行を知らせるときに、台本のどの行かを名指すためである。

use blitz_design::{MValueObject, M不変Data};

use super::再生の台本のparseError;
use super::台本の操作def::台本の操作;
use super::台本の経過時間def::台本の経過時間;
use super::台本の行のparse_error::台本の行のparseError;

/// 台本の行とは、台本のファイルの行番号(1から数える)と、前後の空白を除いた行の文字列と、行を実行する経過時間と、行う操作の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 台本の行 {
    行番号: usize,
    文字列: String,
    経過時間: 台本の経過時間,
    操作: 台本の操作,
}

impl M不変Data for 台本の行 {}
impl MValueObject for 台本の行 {}

impl 台本の行 {
    /// 行番号(1から数える)の行を解析する。空の行と `#` で始まる行は、有効な行ではないため `None` を返す。
    pub(super) fn try_parse行(行番号: usize, 行: &str) -> Result<Option<Self>, 再生の台本のparseError> {
        let 中身 = 行.trim();
        if 中身.is_empty() || 中身.starts_with('#') {
            return Ok(None);
        }
        let (経過時間, 操作) = try_parse経過秒と操作(中身).map_err(|理由| 再生の台本のparseError::行を読めない { 行番号, 行: 中身.to_string(), 理由 })?;
        Ok(Some(Self {
            行番号,
            文字列: 中身.to_string(),
            経過時間,
            操作,
        }))
    }

    /// 台本のファイルの行番号。
    pub(super) fn 行番号(&self) -> usize {
        self.行番号
    }

    /// この行を実行する経過時間。
    pub(super) fn 経過時間(&self) -> 台本の経過時間 {
        self.経過時間
    }

    /// この行が行う操作。
    pub(super) fn 操作(&self) -> &台本の操作 {
        &self.操作
    }

    /// この行が台本を終える行か。
    pub(super) fn 終える行か(&self) -> bool {
        self.操作 == 台本の操作::終える
    }

    /// 標準出力と報告の行で台本の行を名指す、行番号と行の文字列の表記。
    pub(super) fn 表記(&self) -> String {
        format!("{}行目「{}」", self.行番号, self.文字列)
    }
}

// 空白で区切った行の中身を、先頭の経過秒の語と、残りの操作の語と引数として読む。
fn try_parse経過秒と操作(中身: &str) -> Result<(台本の経過時間, 台本の操作), 台本の行のparseError> {
    let 語list: Vec<&str> = 中身.split_whitespace().collect();
    let (秒の語, 残りの語list) = 語list.split_first().ok_or(台本の行のparseError::読めない)?;
    let 経過時間 = 台本の経過時間::parse秒の語(秒の語).ok_or(台本の行のparseError::読めない)?;
    Ok((経過時間, 台本の操作::try_parse語list(残りの語list)?))
}
