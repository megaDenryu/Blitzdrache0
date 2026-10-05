//! 編集文書を保存するファイルの場所。ファイルシステムへ触るのはこの型のメソッドだけであり、書き込みは一時ファイル経由の書き込みを通す。

use std::path::PathBuf;

use blitz_atomic_file_write::{一時ファイル経由の書き込み, 親のディレクトリの扱い};
use blitz_design::{M不変データ, M値オブジェクト};

use crate::保存の内容;

// 文書を新しい置き場へ初めて保存するとき、置き場のディレクトリがまだ無いため作る。
const 親を作る書き込み: 一時ファイル経由の書き込み = 一時ファイル経由の書き込み::生成する(親のディレクトリの扱い::無ければ作る);

/// 保存先とは、開いた編集文書を書き込み、読み直すファイルの場所のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 保存先 {
    パス: PathBuf,
}

impl M不変データ for 保存先 {}
impl M値オブジェクト for 保存先 {}

impl 保存先 {
    /// ファイルのパスを保存先として包む。
    pub fn 生成する(パス: PathBuf) -> Self {
        Self { パス }
    }

    /// 保存の内容を一時ファイル経由の書き込みで保存先へ書く。書き込みの途中で失敗しても、保存先の前の内容は残る。
    pub fn 書き込む(&self, 内容: &保存の内容) -> Result<(), 保存先の入出力の失敗> {
        親を作る書き込み.書き込む(&self.パス, 内容.バイト列()).map_err(|誤り| self.入出力の失敗を作る(入出力の向き::書き込み, &誤り))
    }

    /// 保存先のファイルを読んで保存の内容にする。
    pub fn 読む(&self) -> Result<保存の内容, 保存先の入出力の失敗> {
        std::fs::read(&self.パス).map(保存の内容::生成する).map_err(|誤り| self.入出力の失敗を作る(入出力の向き::読み込み, &誤り))
    }

    fn 入出力の失敗を作る(&self, 向き: 入出力の向き, 誤り: &std::io::Error) -> 保存先の入出力の失敗 {
        保存先の入出力の失敗 {
            向き,
            保存先: self.パス.display().to_string(),
            理由: 誤り.to_string(),
        }
    }
}

/// 保存先の入出力の失敗とは、保存先へ書き込めなかったか、保存先を読めなかったことの理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("保存先 {保存先} {向き}: {理由}")]
pub struct 保存先の入出力の失敗 {
    向き: 入出力の向き,
    保存先: String,
    理由: String,
}

impl M不変データ for 保存先の入出力の失敗 {}
impl M値オブジェクト for 保存先の入出力の失敗 {}

impl 保存先の入出力の失敗 {
    /// 失敗したのが書き込みか読み込みか。
    pub fn 向き(&self) -> 入出力の向き {
        self.向き
    }
}

/// 入出力の向きとは、保存先の入出力の失敗が書き込みで起きたか読み込みで起きたかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 入出力の向き {
    /// 保存先へ書き込めなかった。
    書き込み,
    /// 保存先を読めなかった。
    読み込み,
}

impl M不変データ for 入出力の向き {}
impl M値オブジェクト for 入出力の向き {}

impl std::fmt::Display for 入出力の向き {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            入出力の向き::書き込み => 書き先.write_str("へ書き込めない"),
            入出力の向き::読み込み => 書き先.write_str("を読めない"),
        }
    }
}
