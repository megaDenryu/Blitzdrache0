//! @contract @explain @coupled 空でない文字列: 名前と不変の識別子の中身にする、1文字以上の文字列。空の名前と空の識別子を作れないことを、この型の1か所で守る。
//! ファイルから読み込むときも同じ確認付きの生成手順を通す(serde の try_from)。
//! 注意: この型の形を変えたら、プレハブの開発バージョンと目録の開発バージョンの両方を上げる(契約B4)。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::空でない文字列の生成Error;

// @explain 空でない文字列とは、1文字以上の文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct 空でない文字列(String);

impl M不変Data for 空でない文字列 {}
impl MValueObject for 空でない文字列 {}

impl 空でない文字列 {
    // @explain 文字列から作る。空の文字列ならエラーを返す。
    pub(crate) fn try_from文字列(文字列: String) -> Result<Self, 空でない文字列の生成Error> {
        if 文字列.is_empty() {
            return Err(空でない文字列の生成Error);
        }
        Ok(Self(文字列))
    }

    // @explain 中身の文字列。
    pub(crate) fn as文字列(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for 空でない文字列 {
    type Error = 空でない文字列の生成Error;

    fn try_from(文字列: String) -> Result<Self, Self::Error> {
        Self::try_from文字列(文字列)
    }
}
