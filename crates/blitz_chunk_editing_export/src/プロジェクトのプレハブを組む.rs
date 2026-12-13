//! プロジェクトのプレハブを参照先の表に載せ、実行用のプレハブを組む。

use std::collections::{BTreeMap, BTreeSet};

use blitz_engine::実行用プレハブ;
use blitz_model_editing_core::骨格のファイル;
use blitz_prefab_editing_core::{アセットの識別子, 読んだプレハブ};
use blitz_prefab_editing_export::{try_実行用のプレハブを組む, まとめ方の閾値, 書き出しの参照先の表};

use crate::{プレハブのベイクの知らせ, プレハブのベイク結果, 読めなかったか断られたプレハブ};

pub(crate) fn 組む(読んだ値: &読んだプレハブ) -> (Vec<実行用プレハブ>, プレハブのベイク結果) {
    let mut 読めなかったか断られたlist: Vec<_> = 読んだ値.読み込みの失敗list().iter().cloned().map(読めなかったか断られたプレハブ::読めなかった).collect();
    let mut 識別子set = BTreeSet::new();
    let mut プレハブlist = Vec::new();
    for プレハブ in 読んだ値.プレハブlist() {
        let 識別子 = プレハブ.アセットの識別子();
        if 識別子set.insert(識別子) {
            プレハブlist.push(プレハブ);
        } else {
            読めなかったか断られたlist.push(読めなかったか断られたプレハブ::表記が重なった(識別子));
        }
    }
    let 参照先 = 書き出しの参照先の表::new(プレハブlist.iter().copied(), 骨格のファイルmap(読んだ値.骨格のファイルlist()));
    let mut 実行用のプレハブlist = Vec::new();
    let mut 知らせlist = Vec::new();
    for プレハブ in プレハブlist {
        match try_実行用のプレハブを組む(プレハブ, &参照先, まとめ方の閾値::仮の値) {
            Ok(結果) => {
                let 表記 = 結果.実行用のプレハブ().元のプレハブ();
                知らせlist.extend(結果.適用しなかった値list().iter().cloned().map(|(経路, 値)| プレハブのベイクの知らせ::値を適用しなかった {
                    表記: 表記.clone(), 経路, 値,
                }));
                知らせlist.extend(結果.どこにも無い骨を指す重みの数list().iter().copied().filter(|重み| 重み.組の数() > 0).map(|重み| プレハブのベイクの知らせ::どこにも無い骨を指す重みを除いた {
                    表記: 表記.clone(), 重み,
                }));
                実行用のプレハブlist.push(結果.into実行用のプレハブ());
            }
            Err(理由) => 読めなかったか断られたlist.push(読めなかったか断られたプレハブ::書き出しが断った {
                識別子: プレハブ.アセットの識別子(),
                理由: 理由.to_string(),
            }),
        }
    }
    let 表記list = 実行用のプレハブlist.iter().map(|プレハブ| プレハブ.元のプレハブ().clone()).collect();
    (実行用のプレハブlist, プレハブのベイク結果::new(表記list, 知らせlist, 読めなかったか断られたlist))
}

fn 骨格のファイルmap(骨格list: &[骨格のファイル]) -> BTreeMap<アセットの識別子, &骨格のファイル> {
    let mut 表 = BTreeMap::new();
    for 骨格 in 骨格list {
        表.entry(骨格.アセットの識別子()).or_insert(骨格);
    }
    表
}
