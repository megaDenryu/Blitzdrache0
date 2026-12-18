//! @explain @purpose @rejected 参照先のない記録とは、経過観察の記録が指すファイルか型が、計測に現れないことを表す値のことである。
//! 行数の記録では、行数を数える対象(数えないファイルを除いた走査の対象)に無いことを指す。ファイルを消したか、改名したか、数えない種類のファイルへ移した記録が残っている。
//! 黙って落とすと、消えた先を指す記録が残り続けるため、注意して見るものの最後に1件1行で表示する。

use std::fmt;

use super::並び順の鍵def::並び順の鍵;
use crate::conform::走査した原文の一覧::斜線で揃えたパス;
use crate::型の分量::型の所在;

#[derive(Debug, Clone, Copy)]
enum 記録の項目 {
    行数,
    型の分量,
}

pub struct 参照先のない記録 {
    項目: 記録の項目,
    参照先のパス: String,
}

impl 参照先のない記録 {
    pub fn from行数のファイル(パス: &斜線で揃えたパス) -> Self {
        Self {
            項目: 記録の項目::行数,
            参照先のパス: パス.to_string(),
        }
    }

    pub fn from型の所在(所在: &型の所在) -> Self {
        Self {
            項目: 記録の項目::型の分量,
            参照先のパス: format!("{} の型「{}」", 所在.定義ファイルの文字列(), 所在.型名()),
        }
    }

    pub const fn 行数の記録か(&self) -> bool {
        matches!(self.項目, 記録の項目::行数)
    }

    pub fn 並び順の鍵(&self) -> 並び順の鍵 {
        並び順の鍵::from指す先の名前(self.参照先のパス.clone())
    }
}

impl fmt::Display for 参照先のない記録 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let 項目 = match self.項目 {
            記録の項目::行数 => "行数",
            記録の項目::型の分量 => "型の分量",
        };
        write!(f, "注意 参照先のない記録 {項目}: {}", self.参照先のパス)
    }
}
