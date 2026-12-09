//! 読んだ人物定義: 人物定義のファイルを1つ読んだ結果。人物定義と、読み飛ばした区切りの名前を持つ。

use blitz_design::{MValueObject, M不変Data};

use super::{人物定義のreadError, 人物定義素データ};
use crate::人物定義;

/// 読んだ人物定義とは、人物定義のファイルを1つ読んだ結果のことである。人物定義と、このクレートが定義していないために読み飛ばした区切りの名前(ファイルの中の並び順)を持つ。
/// 読み飛ばした区切りは保存し直さない。名前を結果に残すのは、読み飛ばしを黙って行わないためである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 読んだ人物定義 {
    定義: 人物定義,
    読み飛ばした区切りの名前list: Vec<String>,
}

impl M不変Data for 読んだ人物定義 {}
impl MValueObject for 読んだ人物定義 {}

impl 読んだ人物定義 {
    pub(super) fn new(定義: 人物定義, 読み飛ばした区切りの名前list: Vec<String>) -> Self {
        Self {
            定義, 読み飛ばした区切りの名前list
        }
    }

    /// 人物定義のファイルの中身(JSON のバイト列)を読む。定義していない区切りは読み飛ばし、名前を結果に残す。
    pub fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, 人物定義のreadError> {
        人物定義素データ::try_parseバイト列(バイト列)?.try_into読んだ人物定義()
    }

    /// 読んだ人物定義。
    pub fn 定義(&self) -> &人物定義 {
        &self.定義
    }

    /// 読み飛ばした区切りの名前。ファイルの中の並び順である。読み飛ばさなければ空である。
    pub fn 読み飛ばした区切りの名前list(&self) -> &[String] {
        &self.読み飛ばした区切りの名前list
    }

    /// 読み飛ばした区切りの名前を捨てて、人物定義を取り出す。
    pub fn into定義(self) -> 人物定義 {
        self.定義
    }
}
