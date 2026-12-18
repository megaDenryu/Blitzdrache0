//! @contract @explain @coupled 型の名前: ゲームの物の型とゲームのコンポーネントを、エディターで利用者へ見せる名前。照らし合わせには使わない(照らし合わせは不変の識別子で行う)。
//! 注意: この型の形を変えたら、目録の開発バージョンを上げる。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use super::空でない文字列def::空でない文字列;
use crate::空でない文字列の生成Error;

/// @explain 型の名前とは、ゲームの物の型かゲームのコンポーネントを利用者へ見せる、1文字以上の名前のことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct 型の名前(空でない文字列);

impl M不変Data for 型の名前 {}
impl MValueObject for 型の名前 {}

impl 型の名前 {
    /// @explain 文字列から作る。空の文字列ならエラーを返す。
    pub fn try_from文字列(文字列: String) -> Result<Self, 空でない文字列の生成Error> {
        空でない文字列::try_from文字列(文字列).map(Self)
    }

    pub fn as文字列(&self) -> &str {
        self.0.as文字列()
    }
}
