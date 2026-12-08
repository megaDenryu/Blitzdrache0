//! 今の頂点の位置Map: 今のメッシュの頂点の識別子から位置を検索する表。控えた面の角の位置を「今のメッシュに角の頂点が全部あれば今の位置、1つでも無ければ控えた位置」で決める規則を、この1か所に持つ。
//! 面の値補間(頂点の値の写し直し)と面の角の値補間(UV の写し直し)が、同じこの規則で控えた面を今の位置へ移す。

use std::collections::HashMap;

use blitz_design::MEntity;
use blitz_math::{ローカル, 位置};

use crate::要素の識別子::{識別子のハッシュ器, 識別子を鍵にするMap};
use crate::{メッシュの頂点List, 控えた面, 頂点の識別子};

/// 今の頂点の位置Mapとは、今のメッシュの頂点の識別子から、その頂点の今の位置を検索する表のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 今の頂点の位置Map<'a> {
    位置map: 識別子を鍵にするMap<&'a 頂点の識別子, 位置<ローカル>>,
}

impl<'a> 今の頂点の位置Map<'a> {
    pub(super) fn from今の頂点list(今の頂点list: &'a メッシュの頂点List) -> Self {
        let mut 位置map: 識別子を鍵にするMap<&頂点の識別子, 位置<ローカル>> = HashMap::with_capacity_and_hasher(今の頂点list.len(), 識別子のハッシュ器::default());
        位置map.extend(今の頂点list.iter().map(|頂点| (頂点.識別子(), 頂点.位置())));
        Self { 位置map }
    }

    // 控えた面の角の位置を、角の位置の列へ書き出す。今のメッシュに面の全部の角の頂点があれば今の位置、1つでも無ければ全部の角を控えた位置にする。控えた位置を返す関数は、今のメッシュに無い角の頂点を含む面でだけ呼ぶ。
    // 角の位置の列は、面ごとに確保しないよう、呼び手が使い回す。
    pub(super) fn calc控えた面の角の位置list(&self, 面: &控えた面, 控えた位置: impl Fn(&頂点の識別子) -> 位置<ローカル>, 角の位置list: &mut Vec<位置<ローカル>>) {
        角の位置list.clear();
        角の位置list.extend(面.角の頂点list().iter().map_while(|角| self.位置map.get(角).copied()));
        if 角の位置list.len() != 面.角の頂点list().len() {
            角の位置list.clear();
            角の位置list.extend(面.角の頂点list().iter().map(控えた位置));
        }
    }
}
