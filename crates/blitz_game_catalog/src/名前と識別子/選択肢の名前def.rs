//! 選択肢の名前: 選択肢の欄で選べる名前の1つ。コンポーネントの欄の値として持つのは、選んだ名前だけである。
//! 注意: この型の形を変えたら、プレハブの開発バージョンと目録の開発バージョンの両方を上げる(契約B4)。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use super::空でない文字列def::空でない文字列;
use crate::空でない文字列の生成Error;

/// 選択肢の名前とは、選択肢の欄で選べる名前の1つであり、1文字以上の文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct 選択肢の名前(空でない文字列);

impl M不変Data for 選択肢の名前 {}
impl MValueObject for 選択肢の名前 {}

impl 選択肢の名前 {
    /// 文字列から作る。空の文字列ならエラーを返す。
    pub fn try_from文字列(文字列: String) -> Result<Self, 空でない文字列の生成Error> {
        空でない文字列::try_from文字列(文字列).map(Self)
    }

    /// 中身の文字列。
    pub fn as文字列(&self) -> &str {
        self.0.as文字列()
    }
}
