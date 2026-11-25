//! 材質の名前: 利用者が付ける、材質の名前。確認して作る。

use blitz_design::{MValueObject, M不変Data};

use super::材質の名前の生成Error;

const 文字数の上限: usize = 64;

/// 材質の名前とは、利用者が付ける、材質の名前のことである。空でなく、64文字以下で、制御文字を含まない。名前が重なることは許し、材質は識別子で見分ける。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 材質の名前(String);

impl M不変Data for 材質の名前 {}
impl MValueObject for 材質の名前 {}

impl 材質の名前 {
    /// 文字列を確認して、材質の名前を作る。空か、64文字を超えるか、制御文字を含むなら断る。
    pub fn try_from文字列(文字列: &str) -> Result<Self, 材質の名前の生成Error> {
        if 文字列.is_empty() {
            return Err(材質の名前の生成Error::空である);
        }
        let 文字数 = 文字列.chars().count();
        if 文字数 > 文字数の上限 {
            return Err(材質の名前の生成Error::長すぎる { 文字数, 上限: 文字数の上限 });
        }
        if 文字列.chars().any(char::is_control) {
            return Err(材質の名前の生成Error::制御文字を含む);
        }
        Ok(Self(文字列.to_owned()))
    }

    /// 材質の名前の文字列。
    pub fn 文字列(&self) -> &str {
        &self.0
    }
}
