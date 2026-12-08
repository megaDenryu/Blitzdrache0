//! スキンの層: スキンウェイトを編集し、編集の結果をスキンウェイトの控えとして持つ属性の層。

use std::collections::BTreeSet;
use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::スキンウェイトの控え;
use crate::{頂点のスキンウェイト, 骨の識別子};

/// スキンの層とは、スキンウェイトを編集し、編集の結果を、控えを取った時点の形と頂点ごとのスキンウェイトの組(スキンウェイトの控え)として持つ属性の層のことである(3ds Max の Skin と同じ形)。既定の値は空の控えを持ち、層を足すコマンドで足すスキンの層である。当てると、入力のスキンウェイトの属性をそのまま渡す(下にスキンの層があればその値が見える)。
/// 当てると、入力のメッシュにスキンウェイトの属性を置いたメッシュになる。中身は、塗る・自動で付ける・骨を消すのコマンドだけが書き換える。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct スキンの層 {
    控え: スキンウェイトの控え,
}

impl M不変Data for スキンの層 {}
impl MValueObject for スキンの層 {}

impl スキンの層 {
    /// 控えの中のスキンウェイトが指す骨を、骨の識別子の順に1回ずつ取り出す。ファイルが、スキンの層がモデルの骨格に無い骨を指さないことを確認するために使う。
    pub fn iter指す骨(&self) -> impl Iterator<Item = 骨の識別子> + '_ {
        let 骨set: BTreeSet<骨の識別子> = self
            .控え
            .ウェイトlist()
            .iter()
            .filter_map(|ウェイト| match ウェイト {
                頂点のスキンウェイト::割り当て無し => None,
                頂点のスキンウェイト::割り当てあり(スキンウェイト) => Some(スキンウェイト.組list()),
            })
            .flatten()
            .map(|組| 組.骨())
            .collect();
        骨set.into_iter()
    }

    // 控えから作る。控えを取り直す計算と、保存の形から読むときが使う。
    pub(crate) fn from控え(控え: スキンウェイトの控え) -> Self {
        Self { 控え }
    }

    // 写し直しの控え。
    pub(crate) fn 控え(&self) -> &スキンウェイトの控え {
        &self.控え
    }

    // 控えの中の全部のウェイトで、消す骨の重みを移す先へ移したスキンの層。控えの形は共有し、取り直さない。骨を消すコマンドが使う。
    #[must_use]
    pub(crate) fn with骨の重みを移した(&self, 消す骨: 骨の識別子, 移す先: Option<骨の識別子>) -> Self {
        let ウェイトlist = self.控え.ウェイトlist().iter().map(|ウェイト| ウェイト.with骨の重みを移した(消す骨, 移す先)).collect();
        match スキンウェイトの控え::try_from形とウェイトlist(Arc::clone(self.控え.形()), ウェイトlist) {
            Ok(控え) => Self { 控え },
            Err(理由) => panic!("ウェイトを1つずつ書き換えた列は、控えた形の頂点の数と同じ長さのはずである(破れたのはバグである): {理由}"),
        }
    }
}
