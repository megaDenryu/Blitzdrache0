//! 正規化したクレート名: cargo が同じものとして扱うハイフンと下線を、下線にそろえたクレートの名前。
//!
//! cargo tree の出力はパッケージ宣言のとおりにハイフンを書き、禁じる規則はクレートの名前を下線で書く。
//! そろえる処理をこの型の作る口に置くのは、比べる側の文字列ごとにハイフンを直すと、直し忘れた1か所で禁じるクレートが通るためである。

use std::fmt;

use crate::インストーラーの組み立て::パッケージ名def::パッケージ名;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 正規化したクレート名(String);

impl 正規化したクレート名 {
    /// cargo tree の出力など、宣言のとおりに綴った名前から作る。ハイフンを下線に直す。
    pub(super) fn from宣言の名前(名前: &str) -> Self {
        Self(名前.replace('-', "_"))
    }

    /// パッケージ名から作る。
    pub(super) fn fromパッケージ名(名前: &パッケージ名) -> Self {
        Self::from宣言の名前(&名前.to_string())
    }

    /// 名前が全体で等しいか。
    pub(super) fn 等しいか(&self, 名前: &str) -> bool {
        self.0 == 名前
    }

    /// 名前が前置きで始まるか。
    pub(super) fn 前置きで始まるか(&self, 前置き: &str) -> bool {
        self.0.starts_with(前置き)
    }
}

impl fmt::Display for 正規化したクレート名 {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き手.write_str(&self.0)
    }
}
