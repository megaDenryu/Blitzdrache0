//! 層が所有する名前付きの変位。
use super::編集時の控え;
use super::{シェイプキーの名前, シェイプキーの強さ, シェイプキーの識別子};
use blitz_design::{MEntity, M不変Data, M不変Entity};

/// シェイプキーとは、入力の頂点に足す変位とその強さを名前で扱う値のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct シェイプキー {
    識別子: シェイプキーの識別子,
    名前: シェイプキーの名前,
    強さ: シェイプキーの強さ,
    控え: Option<編集時の控え>,
}
impl M不変Data for シェイプキー {}
impl M不変Entity for シェイプキー {}
impl MEntity for シェイプキー {
    type 識別子 = シェイプキーの識別子;
    fn 識別子(&self) -> &Self::識別子 {
        &self.識別子
    }
}
impl シェイプキー {
    pub(crate) fn from識別子と名前と強さと控え(識別子: シェイプキーの識別子, 名前: シェイプキーの名前, 強さ: シェイプキーの強さ, 控え: Option<編集時の控え>) -> Self {
        Self { 識別子, 名前, 強さ, 控え }
    }

    pub(crate) fn 控え(&self) -> Option<&編集時の控え> {
        self.控え.as_ref()
    }

    /// 利用者が付けた名前。
    pub fn 名前(&self) -> &シェイプキーの名前 {
        &self.名前
    }
    /// 保存した強さ。
    pub fn 強さ(&self) -> シェイプキーの強さ {
        self.強さ
    }
}
