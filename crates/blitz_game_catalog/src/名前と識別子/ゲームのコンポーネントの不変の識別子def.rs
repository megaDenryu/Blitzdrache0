//! @explain @coupled ゲームのコンポーネントの不変の識別子: ゲームのコードが derive の属性で書く、ゲームのコンポーネントの型の名前を変えても変わらない文字列。振る舞いのクレートの `コンポーネントの不変の識別子` と同じ文字列を、所有して持つ。
//! 注意: この型の形を変えたら、プレハブの開発バージョンと目録の開発バージョンの両方を上げる(契約B4)。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use super::空でない文字列def::空でない文字列;
use crate::空でない文字列の生成Error;

/// @explain ゲームのコンポーネントの不変の識別子とは、ゲームのコンポーネントの型の名前を変えても変わらない、1文字以上の文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ゲームのコンポーネントの不変の識別子(空でない文字列);

impl M不変Data for ゲームのコンポーネントの不変の識別子 {}
impl MValueObject for ゲームのコンポーネントの不変の識別子 {}
impl MEntityIdentifier for ゲームのコンポーネントの不変の識別子 {}

impl ゲームのコンポーネントの不変の識別子 {
    /// @explain 文字列から作る。空の文字列ならエラーを返す。
    pub fn try_from文字列(文字列: String) -> Result<Self, 空でない文字列の生成Error> {
        空でない文字列::try_from文字列(文字列).map(Self)
    }

    pub fn as文字列(&self) -> &str {
        self.0.as文字列()
    }
}
