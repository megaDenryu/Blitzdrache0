//! 層が所有する名前付きの変位。
use super::変位の写し直しdef::変位の写し直し;
use super::編集時の控え;
use super::{シェイプキーの名前, シェイプキーの強さ, シェイプキーの識別子};
use crate::位相つきのメッシュ;
use blitz_design::{MEntity, M不変Data, M不変Entity};
use blitz_math::{ローカル, 変位};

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

    // 層へ入るメッシュの全頂点順に写した変位。保存した強さは掛けない。控えが空なら全部零である。頂点を動かすコマンドが、この列に動かした量を足す。
    pub(crate) fn calc入力へ写した変位list(&self, 入力: &位相つきのメッシュ) -> Vec<変位<ローカル>> {
        let Some(控え) = self.控え() else {
            return vec![変位::零(); 入力.頂点list().len()];
        };
        match 変位の写し直し::from形と入力(控え.形(), 入力) {
            変位の写し直し::同じ形 => 控え.変位list().to_vec(),
            変位の写し直し::写し直す(対応) => 対応.iter写し直した変位(控え.変位list()).collect(),
        }
    }

    pub(crate) fn with名前(&self, 名前: シェイプキーの名前) -> Self {
        Self {
            識別子: self.識別子,
            名前,
            強さ: self.強さ,
            控え: self.控え.clone(),
        }
    }

    pub(crate) fn with強さ(&self, 強さ: シェイプキーの強さ) -> Self {
        Self {
            識別子: self.識別子,
            名前: self.名前.clone(),
            強さ,
            控え: self.控え.clone(),
        }
    }

    pub(crate) fn with控え(&self, 控え: 編集時の控え) -> Self {
        Self {
            識別子: self.識別子,
            名前: self.名前.clone(),
            強さ: self.強さ,
            控え: Some(控え),
        }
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
