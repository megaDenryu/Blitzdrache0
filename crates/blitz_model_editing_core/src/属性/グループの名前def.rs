//! グループの名前: 利用者が付ける、要素の集まりの名前。確認して作る。

use blitz_design::{MValueObject, M不変Data};

use crate::グループの名前の生成Error;

const 文字数の上限: usize = 64;

/// グループの名前とは、利用者が付ける、要素の集まりの名前のことである。空でなく、64文字以下で、制御文字を含まない。選択の名前とは別の型であり、選択を予約の名前で表さない。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct グループの名前(String);

impl M不変Data for グループの名前 {}
impl MValueObject for グループの名前 {}

impl グループの名前 {
    /// 文字列を確認して、グループの名前を作る。空か、64文字を超えるか、制御文字を含むなら拒む。
    pub fn try_from文字列(文字列: &str) -> Result<Self, グループの名前の生成Error> {
        if 文字列.is_empty() {
            return Err(グループの名前の生成Error::空である);
        }
        let 文字数 = 文字列.chars().count();
        if 文字数 > 文字数の上限 {
            return Err(グループの名前の生成Error::長すぎる { 文字数, 上限: 文字数の上限 });
        }
        if 文字列.chars().any(char::is_control) {
            return Err(グループの名前の生成Error::制御文字を含む);
        }
        Ok(Self(文字列.to_owned()))
    }

    /// グループの名前の文字列。
    pub fn 文字列(&self) -> &str {
        &self.0
    }
}
