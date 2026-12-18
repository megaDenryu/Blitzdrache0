//! @explain スキンの層: スキンウェイトを編集し、編集の結果をスキンウェイトの控えとして持つ属性の層。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use super::スキンウェイトの控え;
use crate::{頂点のスキンウェイト, 骨の識別子};

/// @explain @external @coupled スキンの層とは、スキンウェイトを編集し、編集の結果を、控えを取った時点の形と頂点ごとのスキンウェイトの組(スキンウェイトの控え)として持つ属性の層のことである(3ds Max の Skin と同じ形)。既定の値は空の控えを持ち、層を足すコマンドで足すスキンの層である。当てると、入力のスキンウェイトの属性をそのまま渡す(下にスキンの層があればその値が見える)。
/// 当てると、入力のメッシュにスキンウェイトの属性を置いたメッシュになる。中身は、塗る・自動で付けるのコマンドだけが書き換える。骨を消しても書き換えず、消した骨を指す重みは、重みを読む所が骨格の読み方で読む。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct スキンの層 {
    控え: スキンウェイトの控え,
}

impl M不変Data for スキンの層 {}
impl MValueObject for スキンの層 {}

impl スキンの層 {
    /// @explain @coupled 控えの中のスキンウェイトが指す骨を、骨の識別子の順に1回ずつ取り出す。プレハブ側で、どのスキンの層も骨を指していないか(指す骨格のファイルを替えてよいか)を確認するときに使う。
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

    // @explain 控えから作る。控えを取り直す計算と、保存の形から読むときが使う。
    pub(crate) fn from控え(控え: スキンウェイトの控え) -> Self {
        Self { 控え }
    }

    // @explain 写し直しの控え。
    pub(crate) fn 控え(&self) -> &スキンウェイトの控え {
        &self.控え
    }
}
