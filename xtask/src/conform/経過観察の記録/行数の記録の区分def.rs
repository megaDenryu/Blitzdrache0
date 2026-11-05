//! 行数の記録の区分とは、記録したファイルを段で判定するか、完成物の形をそのまま写す宣言的データリテラルとして段を当てないかを表す値のことである。
//! 参照: `~/.claude/規約/コード/分割とコメント.md` の「100行を超えてよいかの判定」の条6。

use super::error::記録の行の読み取りError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 行数の記録の区分 {
    段で判定する,
    宣言的データリテラル,
}

impl 行数の記録の区分 {
    pub fn try_from欄(欄: &str) -> Result<Self, 記録の行の読み取りError> {
        match 欄 {
            "段で判定する" => Ok(Self::段で判定する),
            "宣言的データリテラル" => Ok(Self::宣言的データリテラル),
            _ => Err(記録の行の読み取りError::区分が決まった値でない { 欄: 欄.to_string() }),
        }
    }
}
