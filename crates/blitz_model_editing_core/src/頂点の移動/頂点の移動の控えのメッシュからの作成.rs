//! @explain @purpose @see 頂点の移動の控えのメッシュからの作成: 画面が渡した頂点の変位Listと、箱の今の結果のメッシュから、頂点の移動の控えを作る計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 控えの値と不変条件は `頂点の移動の控えdef.rs` が持ち、このファイルは、入力(メッシュと頂点の変位List)から答え(控えか断る理由)を返す1つの計算だけを持つ。
//! 頂点を動かすドラッグでは、コマンドを仮に当てるたびに(毎フレーム)控えを作る。動かす頂点かを面の角ごとに調べるので、表でなく頂点の番号の順の列で調べ、識別子から番号を探す表は識別子が持つハッシュの値をそのまま使う。

use std::collections::BTreeSet;

use blitz_design::MEntity;
use blitz_math::{ローカル, 変位};

use super::{控えた頂点, 頂点の変位List, 頂点の移動の控え, 頂点の移動の控えの生成Error};
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{位相つきのメッシュ, 控えた面, 頂点の番号, 頂点の識別子};

impl 頂点の移動の控え {
    /// @explain @contract 箱の今の結果のメッシュと、頂点の変位Listから、頂点の移動の控えを作る。動かす頂点が1つでもメッシュに無ければ拒む。
    /// 控える頂点は、動かした頂点と、動かした頂点を角に持つ面の角の頂点であり、動かしていない頂点の変位は零である。控える面は、動かした頂点を角に持つ面の全部である。順序はメッシュの並び順と同じである。
    pub(crate) fn try_fromメッシュと頂点の変位list(メッシュ: &位相つきのメッシュ, 変位list: &頂点の変位List) -> Result<Self, 頂点の移動の控えの生成Error> {
        let 番号map: 識別子を鍵にするMap<&頂点の識別子, 頂点の番号> = メッシュ.頂点list().iter頂点の番号と頂点().map(|(番号, 頂点)| (頂点.識別子(), 番号)).collect();
        let mut 頂点ごとの変位list: Vec<Option<変位<ローカル>>> = vec![None; メッシュ.頂点list().len()];
        for 組 in 変位list.変位list() {
            let Some(番号) = 番号map.get(組.頂点()) else {
                return Err(頂点の移動の控えの生成Error::動かす頂点がメッシュに無い { 頂点: 組.頂点().clone() });
            };
            頂点ごとの変位list[番号.添字()] = Some(組.変位());
        }
        let 動かす頂点か = |角: &頂点の番号| 頂点ごとの変位list[角.添字()].is_some();
        let 関わる面list: Vec<_> = メッシュ.面list().iter().filter(|面| 面.角list().iter().any(動かす頂点か)).collect();
        let 動かす頂点の番号list = メッシュ.頂点list().iter頂点の番号と頂点().map(|(番号, _)| 番号).filter(動かす頂点か);
        let 控える頂点set: BTreeSet<頂点の番号> = 動かす頂点の番号list.chain(関わる面list.iter().flat_map(|面| 面.角list().iter().copied())).collect();
        let 頂点list = 控える頂点set
            .iter()
            .map(|番号| {
                let 頂点 = メッシュ.頂点list().頂点(*番号);
                控えた頂点::from識別子と動かす前の位置と変位(頂点.識別子().clone(), 頂点.位置(), 頂点ごとの変位list[番号.添字()].unwrap_or_else(変位::零))
            })
            .collect();
        let 面list = 関わる面list.iter().map(|面| 控えた面::fromメッシュと面(メッシュ, 面)).collect();
        Self::try_from頂点と面(頂点list, 面list)
    }
}
