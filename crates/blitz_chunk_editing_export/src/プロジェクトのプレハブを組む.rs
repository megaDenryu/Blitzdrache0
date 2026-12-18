//! @explain @contract @purpose @external プロジェクトのプレハブを参照先の表に載せ、実行用のプレハブを組む。読んだプレハブを受け取り、組んだプレハブを返す独立した工程である。
//! 同じアセットの識別子のプレハブと骨格のファイルが重なったときは、先に読んだ1つを使い、残りは断られた理由に並べる。コンパイラは同じ安定IDの登録を上書きするためである。

use std::collections::{BTreeMap, BTreeSet};

use blitz_model_editing_core::骨格のファイル;
use blitz_prefab_editing_core::{アセットの識別子, プレハブ, 読んだプレハブ};
use blitz_prefab_editing_export::{try_実行用のプレハブを組む, まとめ方の閾値, 書き出しの参照先の表};

use crate::{プレハブのベイクの知らせ, 組んだプレハブdef::組んだプレハブ, 読めなかったか断られたプレハブ};

impl 組んだプレハブ {
    /// @explain @contract 読んだプレハブのすべてを、実行用のプレハブへ組む。読めなかったものと書き出しで断ったものは、全体を止めずに理由を並べる。
    pub(crate) fn from読んだプレハブ(読んだ値: &読んだプレハブ) -> Self {
        let mut 読めなかったか断られたプレハブlist: Vec<_> = 読んだ値.読み込みの失敗list().iter().cloned().map(読めなかったか断られたプレハブ::読めなかった).collect();
        let (プレハブlist, 重なったプレハブの識別子list) = 識別子の重複を除いて先の1つを残す(読んだ値.プレハブlist(), プレハブ::アセットの識別子);
        let (骨格のファイルlist, 重なった骨格のファイルの識別子list) = 識別子の重複を除いて先の1つを残す(読んだ値.骨格のファイルlist(), 骨格のファイル::アセットの識別子);
        読めなかったか断られたプレハブlist.extend(重なったプレハブの識別子list.into_iter().map(読めなかったか断られたプレハブ::表記が重なった));
        読めなかったか断られたプレハブlist.extend(重なった骨格のファイルの識別子list.into_iter().map(読めなかったか断られたプレハブ::骨格のファイルの表記が重なった));
        let 骨格のファイルmap: BTreeMap<_, _> = 骨格のファイルlist.into_iter().map(|骨格| (骨格.アセットの識別子(), 骨格)).collect();
        let 参照先の表 = 書き出しの参照先の表::new(プレハブlist.iter().copied(), 骨格のファイルmap);
        let mut 実行用のプレハブlist = Vec::new();
        let mut 知らせlist = Vec::new();
        for プレハブ in プレハブlist {
            match try_実行用のプレハブを組む(プレハブ, &参照先の表, まとめ方の閾値::仮の値) {
                Ok(結果) => {
                    let 表記 = 結果.実行用のプレハブ().元のプレハブ();
                    知らせlist.extend(結果.適用しなかった値list().iter().cloned().map(|(経路, 値)| プレハブのベイクの知らせ::値を適用しなかった { 表記: 表記.clone(), 経路, 値 }));
                    知らせlist.extend(
                        結果
                            .どこにも無い骨を指す重みの数list()
                            .iter()
                            .copied()
                            .filter(|重み| 重み.組の数() > 0)
                            .map(|重み| プレハブのベイクの知らせ::どこにも無い骨を指す重みを除いた { 表記: 表記.clone(), 重み }),
                    );
                    実行用のプレハブlist.push(結果.into実行用のプレハブ());
                }
                Err(理由) => 読めなかったか断られたプレハブlist.push(読めなかったか断られたプレハブ::書き出しが断った {
                    識別子: プレハブ.アセットの識別子(),
                    理由: 理由.to_string(),
                }),
            }
        }
        Self::from実行用のプレハブと知らせと断られた理由(実行用のプレハブlist, 知らせlist, 読めなかったか断られたプレハブlist)
    }
}

// @explain 同じアセットの識別子を持つ値のうち、先に読んだ1つを残す。残した値の列と、重なって残さなかった値の識別子の列を返す。
fn 識別子の重複を除いて先の1つを残す<値>(値list: &[値], 識別子を得る: impl Fn(&値) -> アセットの識別子) -> (Vec<&値>, Vec<アセットの識別子>) {
    let mut 識別子set = BTreeSet::new();
    let mut 残した値list = Vec::new();
    let mut 重なった識別子list = Vec::new();
    for 値 in 値list {
        let 値の識別子 = 識別子を得る(値);
        if 識別子set.insert(値の識別子) {
            残した値list.push(値);
        } else {
            重なった識別子list.push(値の識別子);
        }
    }
    (残した値list, 重なった識別子list)
}
