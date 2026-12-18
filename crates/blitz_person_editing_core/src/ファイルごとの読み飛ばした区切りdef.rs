//! @explain ファイルごとの読み飛ばした区切り: 人物定義のファイルが持っていた、このクレートが定義していない区切り。

use blitz_design::{MValueObject, M不変Data};
use blitz_file::絶対ファイルパス;

/// @explain @purpose ファイルごとの読み飛ばした区切りとは、1つの人物定義のファイルが持っていた、このクレートが定義していない区切りの名前の List と、そのファイルのパスの組のことである。書き出し処理は、黙って読み飛ばさないために、これをベイクの結果へ載せて知らせる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ファイルごとの読み飛ばした区切り {
    ファイル: 絶対ファイルパス,
    区切りの名前list: Vec<String>,
}

impl M不変Data for ファイルごとの読み飛ばした区切り {}
impl MValueObject for ファイルごとの読み飛ばした区切り {}

impl ファイルごとの読み飛ばした区切り {
    /// @explain ファイルと、読み飛ばした区切りの名前(ファイルの中の並び順)から作る。
    pub fn new(ファイル: 絶対ファイルパス, 区切りの名前list: Vec<String>) -> Self {
        Self { ファイル, 区切りの名前list }
    }

    pub fn ファイル(&self) -> &絶対ファイルパス {
        &self.ファイル
    }

    /// @explain 読み飛ばした区切りの名前。ファイルの中の並び順である。
    pub fn 区切りの名前list(&self) -> &[String] {
        &self.区切りの名前list
    }
}
