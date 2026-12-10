//! ファイルの台本の操作: 台本の行のうち、エディターの外からファイルをコピーするか消す操作。人がテキストエディターで保存したのと同じく、エディターの外からファイルを書き換えるためにある。
//! 受けるパスは、起動引数と同じく、この型を作る時点で作業フォルダーを基準にした絶対パスへ直す。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::絶対ファイルパス;

use super::台本の行のparse_error::台本の行のparseError;

/// ファイルの台本の操作とは、指定した元のファイルを指定した先へコピーするか、ファイルを消すことのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ファイルの台本の操作 {
    コピーする { 元: 絶対ファイルパス, 先: 絶対ファイルパス },
    消す(絶対ファイルパス),
}

impl M不変Data for ファイルの台本の操作 {}
impl MValueObject for ファイルの台本の操作 {}

impl ファイルの台本の操作 {
    /// 操作の語と引数を、ファイルの操作として読む。ファイルの操作の語でなければ None を返し、語は合うがパスを読めなければ理由を返す。
    pub(super) fn try_parse語list(語list: &[&str]) -> Result<Option<Self>, 台本の行のparseError> {
        let parseパス = |ファイル: &str| 絶対ファイルパス::try_from起動引数(ファイル).map_err(|_| 台本の行のparseError::読めない);
        Ok(Some(match 語list {
            ["コピーする", 元, 先] => Self::コピーする { 元: parseパス(元)?, 先: parseパス(先)? },
            ["消す", ファイル] => Self::消す(parseパス(ファイル)?),
            _ => return Ok(None),
        }))
    }

    /// エディターの外からファイルを書き換えて、その入出力の結果を返す。「コピーする」はコピー先のファイルを一時ファイル経由で書き換え、人がテキストエディターで保存したのと同じにする。
    pub(super) fn try_ファイルを書き換える(&self) -> std::io::Result<()> {
        match self {
            Self::コピーする { 元, 先 } => 元.try_一時ファイル経由でコピーする(先),
            Self::消す(ファイル) => ファイル.try_消す(),
        }
    }
}
