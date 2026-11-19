//! 頂点の移動の写し直し: 覚えた頂点の移動の記録を、今のメッシュの頂点ごとの変位へ写し直す計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 記録の値と不変条件は `頂点の移動の記録def.rs` が持ち、このファイルは、入力(記録と今のメッシュ)から答え(今のメッシュの頂点ごとの変位)を返す1つの計算だけを持つ。

use std::collections::HashMap;

use blitz_design::MEntity;
use blitz_math::{ローカル, 位置, 変位};

use super::写し直しの許容距離;
use super::写し直しの距離def::写し直しの距離;
use super::変位を持つ三角形def::変位を持つ三角形;
use super::記録した面の三角形分割;
use super::頂点の移動の記録;
use crate::{位相つきのメッシュ, 頂点の識別子};

impl 頂点の移動の記録 {
    // 識別子を優先し、対応しない頂点だけを記録した面の最近点から補間する。出力の順序と長さは今のメッシュの頂点listに等しい。
    pub(crate) fn calc写し直した変位list(&self, 今のメッシュ: &位相つきのメッシュ) -> Vec<変位<ローカル>> {
        let 変位map: HashMap<&頂点の識別子, 変位<ローカル>> = self.頂点list().iter().map(|頂点| (頂点.識別子(), 頂点.変位())).collect();
        let mut 三角形list = None;
        let mut 変位list = Vec::with_capacity(今のメッシュ.頂点list().len());
        for 頂点 in 今のメッシュ.頂点list() {
            let 変位 = match 変位map.get(頂点.識別子()) {
                Some(変位) => *変位,
                None => {
                    // 全頂点を識別子で追える場合には、位置の表も面の分割も許容距離も計算しない。
                    let (三角形list, 許容距離) = 三角形list.get_or_insert_with(|| {
                        (記録した面の三角形分割::calc三角形list(self.頂点list(), self.面list(), 今のメッシュ.頂点list()), 写し直しの許容距離::calc許容距離(self.頂点list()))
                    });
                    calc面から写した変位(頂点.位置(), 三角形list, *許容距離)
                }
            };
            変位list.push(変位);
        }
        変位list
    }
}

// 三角形listは面の順、面内の扇の順であり、厳密に近い候補だけへ替えると同距離では先の候補が残る。
fn calc面から写した変位(対象: 位置<ローカル>, 三角形list: &[変位を持つ三角形], 許容距離: 写し直しの距離) -> 変位<ローカル> {
    let mut 最近点: Option<(写し直しの距離, 変位<ローカル>)> = None;
    for 三角形 in 三角形list {
        let 候補 = 三角形.calc最近点の距離と変位(対象);
        if 最近点.as_ref().is_none_or(|最近点| 候補.0 < 最近点.0) {
            最近点 = Some(候補);
        }
    }
    match 最近点 {
        Some((距離, 変位)) if 距離 <= 許容距離 => 変位,
        Some(_) | None => 変位::零(),
    }
}
