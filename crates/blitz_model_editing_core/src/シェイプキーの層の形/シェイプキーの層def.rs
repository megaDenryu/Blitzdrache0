//! 順に合成するシェイプキーの列。
use super::{シェイプキー, シェイプキーの識別子};
use blitz_design::{MValueObject, M不変Data};

/// シェイプキーの層とは、複数のキーの変位を共通の入力へ足す属性の層のことである。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct シェイプキーの層 {
    次の識別子: シェイプキーの識別子,
    キーlist: Vec<シェイプキー>,
}
impl M不変Data for シェイプキーの層 {}
impl MValueObject for シェイプキーの層 {}
/// キーの列と次の番号から層を作れない理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum シェイプキーの層の生成Error {
    /// 現存するキーの番号が次の番号以上である。
    #[error("次に発行する番号がすべてのキーの番号より大きくなければならない")]
    次の番号を発行できない,
    /// 層内で同じ番号が使われている。
    #[error("同じ層に識別子が重複するシェイプキーがある")]
    識別子が重なる,
    /// 層内で同じ名前が使われている。
    #[error("同じ層に名前が重複するシェイプキーがある")]
    名前が重なる,
}
impl M不変Data for シェイプキーの層の生成Error {}
impl MValueObject for シェイプキーの層の生成Error {}

impl シェイプキーの層 {
    pub(crate) fn try_from次の識別子とキーlist(次の識別子: シェイプキーの識別子, キーlist: Vec<シェイプキー>) -> Result<Self, シェイプキーの層の生成Error> {
        let mut 識別子set = std::collections::HashSet::new();
        let mut 名前set = std::collections::HashSet::new();
        for キー in &キーlist {
            if キー.識別子 >= 次の識別子 {
                return Err(シェイプキーの層の生成Error::次の番号を発行できない);
            }
            if !識別子set.insert(キー.識別子) {
                return Err(シェイプキーの層の生成Error::識別子が重なる);
            }
            if !名前set.insert(キー.名前()) {
                return Err(シェイプキーの層の生成Error::名前が重なる);
            }
        }
        Ok(Self { 次の識別子, キーlist })
    }

    // 確定するキーだけがこの控えを受け取り、ほかのキーはそれまでの控えを持ち続ける。
    pub(crate) fn try_calc編集時の控え(&self, 入力: &crate::位相つきのメッシュ, 変位list: Vec<blitz_math::変位<blitz_math::ローカル>>) -> Result<super::編集時の控え, super::編集時の控えの生成Error> {
        use crate::属性の層の形::控えた形;
        use std::sync::Arc;
        let mut 確かめた形 = std::collections::HashSet::new();
        let 形 = self
            .iterシェイプキー()
            .filter_map(|キー| キー.控え.as_ref().map(super::編集時の控え::形))
            .find(|形| 確かめた形.insert(Arc::as_ptr(形)) && 形.メッシュと同じ形か(入力))
            .cloned()
            .unwrap_or_else(|| Arc::new(控えた形::fromメッシュ(入力)));
        super::編集時の控え::try_from形と変位list(形, 変位list)
    }

    /// 次の追加で発行する識別子。
    pub fn 次に足すシェイプキーの識別子(&self) -> シェイプキーの識別子 {
        self.次の識別子
    }
    /// 合成する順のキー。
    pub fn iterシェイプキー(&self) -> impl Iterator<Item = &シェイプキー> {
        self.キーlist.iter()
    }
}
