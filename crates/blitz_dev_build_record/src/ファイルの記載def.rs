//! ファイルの記載: ある役割のファイルについて、出力先の中のファイル名と内容の識別値を書いた組。
//!
//! ビルドの記録の中の1つの役割の行になる。読み込み器が出力先の実際のファイルから作る値も同じ型であり、記録の記載と実際の記載を並べて比べられる。

use std::fmt;

use blitz_file::ファイル名;

use super::ビルドの記録のparseerrordef::ビルドの記録のparseError;
use super::内容の識別値def::内容の識別値;
use super::記録されるファイルの役割def::記録されるファイルの役割Kind;

/// ある役割のファイルの、出力先の中のファイル名と内容の識別値。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ファイルの記載 {
    役割: 記録されるファイルの役割Kind,
    ファイル名: ファイル名,
    識別値: 内容の識別値,
}

impl ファイルの記載 {
    /// 役割とファイル名と内容の識別値から作る。
    pub fn new(役割: 記録されるファイルの役割Kind, 名前: ファイル名, 識別値: 内容の識別値) -> Self {
        Self { 役割, ファイル名: 名前, 識別値 }
    }

    /// このファイルの役割。
    pub fn 役割(&self) -> 記録されるファイルの役割Kind {
        self.役割
    }

    /// 出力先の中のファイル名。
    pub fn ファイル名(&self) -> &ファイル名 {
        &self.ファイル名
    }

    /// 内容の識別値。
    pub fn 識別値(&self) -> 内容の識別値 {
        self.識別値
    }

    // ビルドの記録の役割の行1つ(役割の見出し・ファイル名・内容の識別値をタブで区切ったもの)から作る。行番号は誤りの診断に使う。ビルドの記録の読み取りだけが呼ぶ。
    pub(crate) fn try_parse行(行番号: usize, 行: &str) -> Result<Self, ビルドの記録のparseError> {
        let 項目list: Vec<&str> = 行.split('\t').collect();
        let [見出し, ファイル名の文字, 識別値の文字] = 項目list[..] else {
            return Err(ビルドの記録のparseError::項目の数が違う { 行番号, 項目の数: 項目list.len() });
        };
        let 役割 = 記録されるファイルの役割Kind::parse見出し(見出し).ok_or_else(|| ビルドの記録のparseError::知らない役割 { 行番号, 見出し: 見出し.to_owned() })?;
        let 読み取った名前 = ファイル名::try_new(ファイル名の文字.to_owned()).map_err(|理由| ビルドの記録のparseError::ファイル名が不正 {
            行番号,
            文字: ファイル名の文字.to_owned(),
            理由,
        })?;
        let 識別値 = 内容の識別値::parse表記(識別値の文字).ok_or_else(|| ビルドの記録のparseError::識別値が不正 {
            行番号, 文字: 識別値の文字.to_owned()
        })?;
        Ok(Self::new(役割, 読み取った名前, 識別値))
    }
}

// ビルドの記録の役割の行の形。項目の区切りは、ファイル名が制御文字を含めないことを使ってタブにしている。
impl fmt::Display for ファイルの記載 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}\t{}\t{}", self.役割, self.ファイル名, self.識別値)
    }
}
