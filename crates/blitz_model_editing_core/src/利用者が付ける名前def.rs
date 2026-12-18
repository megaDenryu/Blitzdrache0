//! @explain @coupled 利用者が付ける名前: 画像・材質・シェイプキー・グループ・層の名前が共有する、名前の確認を持つ値。プレハブのゲームオブジェクトの名前と形の名前も、同じ規則で包む。

use blitz_design::{MValueObject, M不変Data};

use crate::利用者が付ける名前の生成Error;

const 文字数の上限: usize = 64;

/// @proof @contract @coupled 利用者が付ける名前とは、空でなく、64文字以下で、制御文字を含まない文字列のことである。画像の名前・材質の名前・シェイプキーの名前・グループの名前・層の名前の確認を1か所に持つ。どの名前かは、包む側の型が持つ。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 利用者が付ける名前(String);

impl M不変Data for 利用者が付ける名前 {}
impl MValueObject for 利用者が付ける名前 {}

impl 利用者が付ける名前 {
    /// @contract @explain 文字列を確認して、利用者が付ける名前を作る。空か、64文字を超えるか、制御文字を含むなら断る。
    pub fn try_from文字列(文字列: &str) -> Result<Self, 利用者が付ける名前の生成Error> {
        if 文字列.is_empty() {
            return Err(利用者が付ける名前の生成Error::空である);
        }
        let 文字数 = 文字列.chars().count();
        if 文字数 > 文字数の上限 {
            return Err(利用者が付ける名前の生成Error::長すぎる { 文字数, 上限: 文字数の上限 });
        }
        if 文字列.chars().any(char::is_control) {
            return Err(利用者が付ける名前の生成Error::制御文字を含む);
        }
        Ok(Self(文字列.to_owned()))
    }

    pub fn 文字列(&self) -> &str {
        &self.0
    }
}
