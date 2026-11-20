//! スキンウェイトの記録: スキンの層が持つ、記録を取った時点の形と、頂点ごとのスキンウェイトの列。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{スキンウェイトの記録の生成Error, 記録した形};
use crate::頂点のスキンウェイト;

/// スキンウェイトの記録とは、スキンの層が持つ、記録を取った時点の形(記録した形)と、その形の頂点の順の頂点ごとのスキンウェイトの列の組のことである。ウェイトの数は形の頂点の数に等しい。
/// 形は `Arc` で持ち、下の層が変わっていないときの塗りでは前の形を共有する。そうすると、取り消しの材料と仮の計算の複製は、実質ウェイトの列だけになる。クレートの外へ公開しない(画面はメッシュの属性を読む)。中身の私有の形(空間の索引など)は、写し直しを書く任務が広げてよい。
#[derive(Debug, Clone, Default)]
pub(crate) struct スキンウェイトの記録 {
    形: Arc<記録した形>,
    ウェイトlist: Vec<頂点のスキンウェイト>,
}

impl M不変Data for スキンウェイトの記録 {}
impl MValueObject for スキンウェイトの記録 {}

// 形が同じ `Arc` なら、形の中身は比べない(形は大きく、塗りでは前の形を共有するため)。違う `Arc` なら中身を比べる。ウェイトの列は常に比べる。
impl PartialEq for スキンウェイトの記録 {
    fn eq(&self, 他: &Self) -> bool {
        (Arc::ptr_eq(&self.形, &他.形) || self.形 == 他.形) && self.ウェイトlist == 他.ウェイトlist
    }
}

impl スキンウェイトの記録 {
    pub(crate) fn 空か(&self) -> bool {
        self.形.頂点list().is_empty()
    }

    // 頂点も面も持たない空の記録。層を足すコマンドで足すスキンの層が持つ。
    pub(crate) fn empty() -> Self {
        Self::default()
    }

    // 形とウェイトの列を確かめて、記録を作る。ウェイトの数が形の頂点の数と違えば断る。
    pub(crate) fn try_from形とウェイトlist(形: Arc<記録した形>, ウェイトlist: Vec<頂点のスキンウェイト>) -> Result<Self, スキンウェイトの記録の生成Error> {
        let 頂点の数 = 形.頂点list().len();
        if ウェイトlist.len() != 頂点の数 {
            return Err(スキンウェイトの記録の生成Error::ウェイトの数が頂点の数と違う {
                ウェイトの数: ウェイトlist.len(), 頂点の数
            });
        }
        Ok(Self { 形, ウェイトlist })
    }

    // 記録した形。
    pub(crate) fn 形(&self) -> &Arc<記録した形> {
        &self.形
    }

    // 頂点ごとのスキンウェイトの列。記録した形の頂点の順である。
    pub(crate) fn ウェイトlist(&self) -> &[頂点のスキンウェイト] {
        &self.ウェイトlist
    }
}
