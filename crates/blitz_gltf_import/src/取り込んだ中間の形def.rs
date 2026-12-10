//! 取り込んだ中間の形: 契約a1 の2段階目の結果。単位a2 がプレハブのコマンドへ組む材料と、知らせの列。

use blitz_design::{MValueObject, M不変Data};

use crate::{ノードの材料, 取り込みの知らせ, 形の材料, 材質の材料, 画像の材料};

/// 取り込んだ中間の形とは、ノードの材料の列(先行順)・形の材料の列・材質の材料の列・画像の材料の列・知らせの列の組のことである。どの列も、決め12 の「初めて使われた順」で並び、同じ入力からは同じ中間の形ができる。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 取り込んだ中間の形 {
    ノードlist: Vec<ノードの材料>,
    形list: Vec<形の材料>,
    材質list: Vec<材質の材料>,
    画像list: Vec<画像の材料>,
    知らせlist: Vec<取り込みの知らせ>,
}

impl M不変Data for 取り込んだ中間の形 {}
impl MValueObject for 取り込んだ中間の形 {}

impl 取り込んだ中間の形 {
    /// 5つの列から作る。
    pub(crate) fn from列(ノードlist: Vec<ノードの材料>, 形list: Vec<形の材料>, 材質list: Vec<材質の材料>, 画像list: Vec<画像の材料>, 知らせlist: Vec<取り込みの知らせ>) -> Self {
        Self {
            ノードlist,
            形list,
            材質list,
            画像list,
            知らせlist,
        }
    }

    /// ノードの材料の列。先行順である。
    pub(crate) fn ノードlist(&self) -> &[ノードの材料] {
        &self.ノードlist
    }

    /// 形の材料の列。
    pub(crate) fn 形list(&self) -> &[形の材料] {
        &self.形list
    }

    /// 材質の材料の列。
    pub(crate) fn 材質list(&self) -> &[材質の材料] {
        &self.材質list
    }

    /// 画像の材料の列。
    pub(crate) fn 画像list(&self) -> &[画像の材料] {
        &self.画像list
    }

    /// 知らせの列。
    pub(crate) fn 知らせlist(&self) -> &[取り込みの知らせ] {
        &self.知らせlist
    }
}
