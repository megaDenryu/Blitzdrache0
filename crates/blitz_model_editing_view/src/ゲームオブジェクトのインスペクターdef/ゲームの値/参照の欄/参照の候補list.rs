//! @explain @purpose @see 参照の候補List: 参照の欄が求める1つの型について、木でその型を持つゲームオブジェクトの候補を、木の先行順に並べた値。参照の候補Map が1回だけ作り、`Arc` で共有して読む。
//! 候補の文字(経路)まで同じ候補が複数あるときは、その候補だけに選択欄での順番を添えて、選択欄で見分けられるようにする。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8と判断11。

use std::collections::BTreeMap;

use blitz_design::M共有される不変Data;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

use super::参照の候補def::参照の候補;

/// @explain 参照の候補Listとは、参照の欄が求める1つの型を持つゲームオブジェクトの候補を、木の先行順に並べたもののことである。
#[derive(Debug, PartialEq, Default)]
pub(in super::super) struct 参照の候補List {
    候補list: Vec<参照の候補>,
}

impl M共有される不変Data for 参照の候補List {}

impl 参照の候補List {
    /// @explain 木の先行順に並べた候補から作る。文字が同じ候補が複数あれば、その候補だけに選択欄での順番を添える。
    pub(in super::super) fn from先行順の候補list(候補list: Vec<参照の候補>) -> Self {
        let mut 表示ごとの件数map: BTreeMap<String, usize> = BTreeMap::new();
        for 候補 in &候補list {
            *表示ごとの件数map.entry(候補.表示().to_owned()).or_default() += 1;
        }
        let 見分けられる候補list = 候補list
            .into_iter()
            .enumerate()
            .map(|(位置, 候補)| {
                if 表示ごとの件数map.get(候補.表示()).is_some_and(|数| *数 > 1) {
                    候補.with順番を添えた値(位置 + 1)
                } else {
                    候補
                }
            })
            .collect();
        Self { 候補list: 見分けられる候補list }
    }

    /// @explain 候補を木の先行順に取り出す。
    pub(in super::super) fn iter候補(&self) -> impl Iterator<Item = &参照の候補> {
        self.候補list.iter()
    }

    /// @explain 結ぶ先のゲームオブジェクトの候補。候補に無ければ無い。
    pub(in super::super) fn find候補(&self, 先: ゲームオブジェクトの識別子) -> Option<&参照の候補> {
        self.候補list.iter().find(|候補| 候補.先() == 先)
    }

    pub(in super::super) fn 候補が無いか(&self) -> bool {
        self.候補list.is_empty()
    }
}
