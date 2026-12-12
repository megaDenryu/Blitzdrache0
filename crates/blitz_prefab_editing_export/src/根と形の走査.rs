//! 木から根を割り出し、根ごとに形の配置を先行順で返す。根の切り替わりと、根からの変換の合成をここで扱う。

use std::collections::BTreeSet;

use blitz_math::{ローカル, 変換};
use blitz_model_editing_core::形の識別子;
use blitz_prefab_editing_core::{ゲームオブジェクトの木, ゲームオブジェクトの識別子, コンポーネント};

use crate::動く部分木の根def::{計画の根, 計画の根の添字};
use crate::置き方の計画def::{try_配置する物, 置き方の計画Error};

pub(crate) type 先行順の配置 = Vec<(形の識別子, 変換<ローカル, ローカル>)>;

fn try_calc根の候補(木: &ゲームオブジェクトの木) -> Result<BTreeSet<ゲームオブジェクトの識別子>, 置き方の計画Error> {
    let mut 候補 = BTreeSet::new();
    for 識別子 in 木.calc先行順の識別子list() {
        let 物 = 木.findゲームオブジェクト(識別子).unwrap_or_else(|| panic!("先行順の識別子は木にある"));
        if let Some(物) = try_配置する物(識別子, 物)? {
            let 型と参照 = 物.ゲームの物の型と参照();
            let 専用worldが変換を持つ = 物.コンポーネントlist().コンポーネントlist().iter().any(|部品| match 部品 {
                コンポーネント::形(_) | コンポーネント::ゲーム(_) => false,
            });
            if 型と参照.型().is_some() || 専用worldが変換を持つ {
                候補.insert(識別子);
            }
            候補.extend(型と参照.参照map().values().filter_map(ゲームオブジェクトの識別子::from同じファイルの中を指す値));
        }
    }
    Ok(候補)
}

fn check掛け切った変換(識別子: ゲームオブジェクトの識別子, 値: 変換<ローカル, ローカル>) -> Result<(), 置き方の計画Error> {
    if !値.全成分が有限か() || !値.逆変換する().全成分が有限か() {
        return Err(置き方の計画Error::掛け切った変換が不正(識別子));
    }
    Ok(())
}

pub(crate) fn try_calc根ごとの配置(木: &ゲームオブジェクトの木) -> Result<Vec<(計画の根, 先行順の配置)>, 置き方の計画Error> {
    let 候補 = try_calc根の候補(木)?;
    let mut 根ごとの配置 = vec![(計画の根::プレハブ全体, Vec::new())];
    let 恒等変換 = 変換::原点と軸が一致する変換();
    let mut 残り = vec![(ゲームオブジェクトの識別子::根, 計画の根の添字::new(0), 恒等変換)];
    while let Some((識別子, 親の根, 親までの変換)) = 残り.pop() {
        let 物 = 木.findゲームオブジェクト(識別子).unwrap_or_else(|| panic!("子の識別子は木にある"));
        let (根, 置き方) = match try_配置する物(識別子, 物)? {
            None => (親の根, 親までの変換),
            Some(物) => {
                let ローカル変換 = 物.ローカル変換();
                let (根, 置き方) = if 候補.contains(&識別子) {
                    check掛け切った変換(識別子, 親までの変換)?;
                    let 根 = 計画の根の添字::new(根ごとの配置.len());
                    根ごとの配置.push((
                        計画の根::ゲームオブジェクト {
                            親の根,
                            元のゲームオブジェクト: 識別子,
                            親の根から親までの変換: 親までの変換,
                            ローカル変換,
                        },
                        Vec::new(),
                    ));
                    (根, 恒等変換)
                } else {
                    (親の根, ローカル変換.to変換().合成する(親までの変換))
                };
                for 部品 in 物.コンポーネントlist().コンポーネントlist() {
                    match 部品 {
                        コンポーネント::形(形) => {
                            check掛け切った変換(識別子, 置き方)?;
                            根ごとの配置[根.添字()].1.push((形.形(), 置き方));
                        }
                        コンポーネント::ゲーム(_) => {}
                    }
                }
                (根, 置き方)
            }
        };
        let 子の列 = 木.find子list(識別子).unwrap_or_else(|| panic!("木のノードは子の列を持つ"));
        残り.extend(子の列.iter().rev().map(|子| (*子, 根, 置き方)));
    }
    Ok(根ごとの配置)
}
