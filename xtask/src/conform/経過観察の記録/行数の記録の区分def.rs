//! 行数の記録の区分とは、記録したファイルに健康診断の判定を当てるか、完成物の形をそのまま写す宣言的データリテラルとして判定を当てないかを表す値のことである。
//! 参照: `~/.claude/規約/コード/分割とコメント.md` の「100行を超えてよいかの判定」の条6。

use super::error::記録の行のparseError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 行数の記録の区分 {
    判定を当てる,
    宣言的データリテラル,
}

impl 行数の記録の区分 {
    pub fn try_from欄(欄: &str) -> Result<Self, 記録の行のparseError> {
        match 欄 {
            "判定を当てる" => Ok(Self::判定を当てる),
            "宣言的データリテラル" => Ok(Self::宣言的データリテラル),
            _ => Err(記録の行のparseError::区分が決まった値でない { 欄: 欄.to_string() }),
        }
    }
}
