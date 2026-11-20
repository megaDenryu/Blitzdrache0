//! 頂点の移動の記録のメッシュからの作成: 画面が渡した頂点の変位Listと、箱の今の結果のメッシュから、頂点の移動の記録を作る計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 記録の値と不変条件は `頂点の移動の記録def.rs` が持ち、このファイルは、入力(メッシュと頂点の変位List)から答え(記録か断る理由)を返す1つの計算だけを持つ。

use std::collections::{BTreeSet, HashMap};

use blitz_design::MEntity;
use blitz_math::{ローカル, 変位};

use super::{記録した面, 記録した頂点, 頂点の変位List, 頂点の移動の記録, 頂点の移動の記録の生成Error};
use crate::{位相つきのメッシュ, 頂点の番号, 頂点の識別子};

impl 頂点の移動の記録 {
    /// 箱の今の結果のメッシュと、頂点の変位Listから、頂点の移動の記録を作る。動かす頂点が1つでもメッシュに無ければ拒む。
    /// 記録する頂点は、動かした頂点と、動かした頂点を角に持つ面の角の頂点であり、動かしていない頂点の変位は零である。記録する面は、動かした頂点を角に持つ面の全部である。順序はメッシュの並び順と同じである。
    pub(crate) fn try_fromメッシュと頂点の変位list(メッシュ: &位相つきのメッシュ, 変位list: &頂点の変位List) -> Result<Self, 頂点の移動の記録の生成Error> {
        let 番号map: HashMap<&頂点の識別子, 頂点の番号> = メッシュ.iter頂点の番号と頂点().map(|(番号, 頂点)| (頂点.識別子(), 番号)).collect();
        let mut 変位map: HashMap<頂点の番号, 変位<ローカル>> = HashMap::new();
        for 組 in 変位list.変位list() {
            let Some(番号) = 番号map.get(組.頂点()) else {
                return Err(頂点の移動の記録の生成Error::動かす頂点がメッシュに無い { 頂点: 組.頂点().clone() });
            };
            変位map.insert(*番号, 組.変位());
        }
        let 関わる面list: Vec<_> = メッシュ.面list().iter().filter(|面| 面.角list().iter().any(|角| 変位map.contains_key(角))).collect();
        let 記録する頂点set: BTreeSet<頂点の番号> = 変位map.keys().copied().chain(関わる面list.iter().flat_map(|面| 面.角list().iter().copied())).collect();
        let 頂点list = 記録する頂点set
            .iter()
            .map(|番号| {
                let 頂点 = メッシュ.頂点(*番号);
                記録した頂点::from識別子と動かす前の位置と変位(頂点.識別子().clone(), 頂点.位置(), 変位map.get(番号).copied().unwrap_or_else(変位::零))
            })
            .collect();
        let 面list = 関わる面list.iter().map(|面| 記録した面::from識別子と角の頂点(面.識別子().clone(), メッシュ.面の角の頂点の識別子list(面))).collect();
        Self::try_from頂点と面(頂点list, 面list)
    }
}
