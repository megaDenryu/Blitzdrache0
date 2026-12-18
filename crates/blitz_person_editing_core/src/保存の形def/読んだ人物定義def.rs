//! @explain 読んだ人物定義: 人物定義のファイルを1つ読んだ結果。人物定義と、最上位に書かれていた区切りのList(知らない区切りを含む)を持つ。

use blitz_design::{MValueObject, M不変Data};

use super::{人物定義のreadError, 人物定義素データ, 書かれた区切りList};
use crate::人物定義;

/// @explain @purpose @coupled 読んだ人物定義とは、人物定義のファイルを1つ読んだ結果のことである。人物定義と、最上位に書かれていた区切りの順(このクレートが定義していないために人物定義へ入れなかった区切りを含む)を持つ。
/// 人物定義へ入れなかった区切りの名前を結果に残すのは、読み飛ばしを黙って行わないためである。区切りの中身は、人物定義のファイルが保存で書き戻す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 読んだ人物定義 {
    定義: 人物定義,
    書かれた区切りlist: 書かれた区切りList,
    読み飛ばした区切りの名前list: Vec<String>,
}

impl M不変Data for 読んだ人物定義 {}
impl MValueObject for 読んだ人物定義 {}

impl 読んだ人物定義 {
    pub(super) fn new(定義: 人物定義, 書かれた区切りlist: 書かれた区切りList) -> Self {
        let 読み飛ばした区切りの名前list = 書かれた区切りlist.to知らない区切りの名前list();
        Self {
            定義,
            書かれた区切りlist,
            読み飛ばした区切りの名前list,
        }
    }

    /// @explain 人物定義のファイルの中身(JSON のバイト列)を読む。定義していない区切りは人物定義へ入れず、名前を結果に残す。
    pub fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, 人物定義のreadError> {
        人物定義素データ::try_parseバイト列(バイト列)?.try_into読んだ人物定義()
    }

    pub fn 定義(&self) -> &人物定義 {
        &self.定義
    }

    /// @explain 人物定義へ入れなかった区切りの名前。ファイルに書かれた順である。読み飛ばさなければ空である。
    pub fn 読み飛ばした区切りの名前list(&self) -> &[String] {
        &self.読み飛ばした区切りの名前list
    }

    /// @explain 読み飛ばした区切りの名前を捨てて、人物定義を取り出す。
    pub fn into定義(self) -> 人物定義 {
        self.定義
    }

    // @explain 人物定義と、最上位に書かれていた区切りのListに分ける。人物定義のファイルが作るときに使う。
    pub(crate) fn into定義と書かれた区切りlist(self) -> (人物定義, 書かれた区切りList) {
        (self.定義, self.書かれた区切りlist)
    }
}
