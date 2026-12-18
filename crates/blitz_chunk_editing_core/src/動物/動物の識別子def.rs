//! @proof @contract @see 動物の識別子: 世界に置いた動物1匹を、世界の中で見分ける名前。
//! 置くときは `<動物定義の識別子の表記>_<番号>` にし、番号は世界の動物で使っていない最小の番号にする(`世界の動物::try_calc置く動物の配置`)。
//! 保存の形から読んだ名前は、この形でなくても空でなければ受け入れる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「最小契約」の5と「動物」の5。

use std::fmt;

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

use crate::{動物の確認Error, 動物定義の識別子};

/// @proof 動物の識別子とは、世界に置いた動物1匹を世界の中で見分ける、空でない名前のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 動物の識別子(String);

impl M不変Data for 動物の識別子 {}
impl MValueObject for 動物の識別子 {}
impl MEntityIdentifier for 動物の識別子 {}

impl 動物の識別子 {
    /// @explain @contract 名前が空でないことを検査して作る。
    pub fn try_new(名前: String) -> Result<Self, 動物の確認Error> {
        if 名前.is_empty() {
            return Err(動物の確認Error::識別子が空);
        }
        Ok(Self(名前))
    }

    /// @explain 動物定義の識別子と番号から `<表記>_<番号>` の名前を作る。
    pub fn from定義と番号(定義: 動物定義の識別子, 番号: u32) -> Self {
        Self(format!("{}_{番号}", 定義.表記()))
    }

    /// @explain 名前の表記。保存の形へ書くときと、画面に出すときに使う。
    pub fn 表記(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for 動物の識別子 {
    fn fmt(&self, 書き出し先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き出し先.write_str(&self.0)
    }
}
