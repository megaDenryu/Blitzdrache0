//! ファイルの表記: 起動引数か Gemini の結果が書いた、ファイルのパスの文字列。リポジトリのルートからの相対パスか絶対パスであり、絶対ファイルパスへ直すメソッドを1つだけ持つ。
//!
//! 相対パスを作業ディレクトリでなくリポジトリのルートから読むのは、Gemini がリポジトリのルートを作業ディレクトリにして動き、結果に書く相対パスもそこからのものだからである。
//! 逆斜線は斜線へそろえてから読む。Windows で書いた相対パスも、斜線で区切った表記の読み取り(`blitz_file`)が受け付ける形にするためである。

use std::fmt;
use std::path::Path;

use blitz_file::{相対ファイルパス, 絶対ディレクトリパス, 絶対ファイルパス};

use super::依頼の失敗def::日本語の検査の依頼Error;

/// ファイルのパスの文字列。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ファイルの表記(String);

impl ファイルの表記 {
    /// 書かれたとおりの文字列を持つ。
    pub(crate) fn new(表記: String) -> Self {
        Self(表記)
    }

    /// 人が読む表記。リポジトリのルートの下にあればルートからの斜線で区切った相対パスにし、無ければ絶対パスのままにする。
    pub(crate) fn from絶対ファイルパス(ルート: &絶対ディレクトリパス, ファイル: &絶対ファイルパス) -> Self {
        match 相対ファイルパス::calc基準からファイルへの相対(ルート, ファイル) {
            Some(相対) => Self(相対.to_string()),
            None => Self(ファイル.to_string()),
        }
    }

    /// 逆斜線を斜線へそろえ、前後の空白と先頭の `./` を除いた表記。同じファイルを指す表記どうしを比べるときに使う。
    pub(crate) fn 斜線にそろえた表記(&self) -> String {
        let そろえた = self.0.trim().replace('\\', "/");
        そろえた.strip_prefix("./").map_or_else(|| そろえた.clone(), ToString::to_string)
    }

    /// 斜線にそろえた表記から、ルートの下の絶対パスならルートの部分を除いた表記。ルートの下に無い絶対パスと相対パスは、斜線にそろえたままにする。ルートの部分は英字の大文字と小文字を区別せずに比べる。
    pub(crate) fn ルートからの相対にそろえた表記(&self, ルート: &絶対ディレクトリパス) -> String {
        let そろえた = self.斜線にそろえた表記();
        let ルートの表記 = format!("{}/", ルート.to_string().replace('\\', "/").trim_end_matches('/'));
        match そろえた.get(..ルートの表記.len()) {
            Some(頭) if 頭.eq_ignore_ascii_case(&ルートの表記) => そろえた.get(ルートの表記.len()..).unwrap_or_default().to_string(),
            _ => そろえた,
        }
    }

    /// 絶対パスならそのまま、相対パスならリポジトリのルートからのパスとして、絶対ファイルパスへ直す。
    pub(crate) fn try_to絶対ファイルパス(&self, ルート: &絶対ディレクトリパス) -> Result<絶対ファイルパス, 日本語の検査の依頼Error> {
        let パスにできない = |理由: String| 日本語の検査の依頼Error::パスにできない { 表記: self.0.clone(), 理由 };
        if Path::new(self.0.trim()).is_absolute() {
            return 絶対ファイルパス::try_from起動引数(self.0.trim()).map_err(|理由| パスにできない(理由.to_string()));
        }
        let 相対 = 相対ファイルパス::try_from斜線で区切った表記(&self.斜線にそろえた表記()).map_err(|理由| パスにできない(理由.to_string()))?;
        Ok(ルート.相対ファイルパスを繋ぐ(&相対))
    }
}

impl fmt::Display for ファイルの表記 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{}", self.0)
    }
}
