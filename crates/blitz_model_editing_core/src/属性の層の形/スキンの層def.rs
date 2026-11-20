//! スキンの層: スキンウェイトを編集し、編集の結果をスキンウェイトの記録として持つ属性の層。

use std::collections::BTreeSet;
use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::スキンウェイトの記録;
use crate::{頂点のスキンウェイト, 骨の識別子};

/// スキンの層とは、スキンウェイトを編集し、編集の結果を、記録を取った時点の形と頂点ごとのスキンウェイトの組(スキンウェイトの記録)として持つ属性の層のことである(3ds Max の Skin と同じ形)。
/// 当てると、入力のメッシュにスキンウェイトの属性を置いたメッシュになる。中身は、塗る・自動で付ける・骨を消すのコマンドだけが書き換える。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct スキンの層 {
    記録: スキンウェイトの記録,
}

impl M不変Data for スキンの層 {}
impl MValueObject for スキンの層 {}

impl スキンの層 {
    /// 空の記録を持つスキンの層。層を足すコマンドで足すスキンの層である。当てると、入力のスキンウェイトの属性をそのまま渡す(下にスキンの層があればその値が見える)。
    pub fn empty() -> Self {
        Self::default()
    }

    /// 記録の中のスキンウェイトが指す骨を、骨の識別子の順に1回ずつ取り出す。ファイルが、スキンの層が骨格に無い骨を指さないことを確かめるために使う。
    pub fn iter指す骨(&self) -> impl Iterator<Item = 骨の識別子> + '_ {
        let 骨set: BTreeSet<骨の識別子> = self
            .記録
            .ウェイトlist()
            .iter()
            .filter_map(|ウェイト| match ウェイト {
                頂点のスキンウェイト::割り当て無し => None,
                頂点のスキンウェイト::割り当てた(スキンウェイト) => Some(スキンウェイト.組list()),
            })
            .flatten()
            .map(|組| 組.骨())
            .collect();
        骨set.into_iter()
    }

    // 記録から作る。記録を取り直す計算と、保存の形から読むときが使う。
    pub(crate) fn from記録(記録: スキンウェイトの記録) -> Self {
        Self { 記録 }
    }

    // 写し直しの記録。
    pub(crate) fn 記録(&self) -> &スキンウェイトの記録 {
        &self.記録
    }

    // 記録の中の全部のウェイトで、消す骨の重みを移す先へ移したスキンの層。記録の形は共有し、取り直さない。骨を消すコマンドが使う。
    #[must_use]
    pub(crate) fn with骨の重みを移した(&self, 消す骨: 骨の識別子, 移す先: Option<骨の識別子>) -> Self {
        let ウェイトlist = self.記録.ウェイトlist().iter().map(|ウェイト| ウェイト.with骨の重みを移した(消す骨, 移す先)).collect();
        match スキンウェイトの記録::try_from形とウェイトlist(Arc::clone(self.記録.形()), ウェイトlist) {
            Ok(記録) => Self { 記録 },
            Err(理由) => panic!("ウェイトを1つずつ書き換えた列は、記録した形の頂点の数と同じ長さのはずである(破れたのはバグである): {理由}"),
        }
    }
}
