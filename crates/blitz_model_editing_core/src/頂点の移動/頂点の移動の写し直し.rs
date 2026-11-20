//! 頂点の移動の写し直し: 覚えた頂点の移動の記録を、今のメッシュの頂点ごとの変位へ写し直す計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 記録の値と不変条件は `頂点の移動の記録def.rs` が持ち、このファイルは、入力(記録と今のメッシュ)から答え(今のメッシュの頂点ごとの変位)を返す1つの計算だけを持つ。

use std::collections::HashMap;

use blitz_design::MEntity;
use blitz_math::{ローカル, 変位};

use super::面の変位補間def::面の変位補間;
use super::頂点の移動の記録;
use crate::{位相つきのメッシュ, 頂点の識別子};

impl 頂点の移動の記録 {
    // 識別子を優先し、対応しない頂点だけを記録した面の最近点から補間する。出力の順序と長さは今のメッシュの頂点listに等しい。
    pub(crate) fn calc写し直した変位list(&self, 今のメッシュ: &位相つきのメッシュ) -> Vec<変位<ローカル>> {
        let 変位map: HashMap<&頂点の識別子, 変位<ローカル>> = self.頂点list().iter().map(|頂点| (頂点.識別子(), 頂点.変位())).collect();
        let mut 面の補間 = None;
        let mut 変位list = Vec::with_capacity(今のメッシュ.頂点list().len());
        for 頂点 in 今のメッシュ.頂点list() {
            let 変位 = match 変位map.get(頂点.識別子()) {
                Some(変位) => *変位,
                None => {
                    // 識別子で追えない頂点が初めて現れたときに1回だけ作る。今のメッシュの頂点が全部記録にある場合だけ作らずに済む(記録は動かした頂点の周りしか持たないので、多くの場合は作ることになる)。
                    let 面の補間 = 面の補間.get_or_insert_with(|| 面の変位補間::from頂点と面(self.頂点list(), self.面list(), 今のメッシュ.頂点list()));
                    面の補間.calc変位(頂点.位置())
                }
            };
            変位list.push(変位);
        }
        変位list
    }
}
