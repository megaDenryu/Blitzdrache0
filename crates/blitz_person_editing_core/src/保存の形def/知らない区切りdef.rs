//! @explain 知らない区切り: 人物定義の最上位に書かれていた、このクレートが定義していない区切りを、名前と書かれた文字のまま持つ。

use blitz_design::{MValueObject, M不変Data};
use serde_json::value::RawValue;

/// @explain @contract 知らない区切りとは、人物定義の最上位に書かれていた、このクレートが定義していない区切り(`見た目` など)のことである。
/// 区切りの名前と、ファイルに書かれていた中身の JSON の文字をそのまま持つ。保存するときは、元の位置へ中身を1文字も変えずに書き戻す。
#[derive(Debug, Clone)]
pub struct 知らない区切り {
    名前: String,
    書かれた文字: Box<RawValue>,
}

impl M不変Data for 知らない区切り {}
impl MValueObject for 知らない区切り {}

impl PartialEq for 知らない区切り {
    fn eq(&self, 他: &Self) -> bool {
        self.名前 == 他.名前 && self.書かれた文字.get() == 他.書かれた文字.get()
    }
}

impl Eq for 知らない区切り {}

impl 知らない区切り {
    pub(super) fn new(名前: String, 書かれた文字: Box<RawValue>) -> Self {
        Self { 名前, 書かれた文字 }
    }

    /// @explain 区切りの名前。ファイルの最上位のキーとして書かれていた文字である。
    pub fn 名前(&self) -> &str {
        &self.名前
    }

    /// @explain ファイルに書かれていた中身の JSON の文字。字下げと改行も書かれたままである。
    pub fn 書かれた文字(&self) -> &str {
        self.書かれた文字.get()
    }

    // @explain 保存で書き戻すための、書かれた文字を JSON の値として包んだもの。
    pub(super) fn 書き戻す値(&self) -> &RawValue {
        &self.書かれた文字
    }
}
