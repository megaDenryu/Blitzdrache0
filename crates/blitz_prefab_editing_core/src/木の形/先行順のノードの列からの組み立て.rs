// @explain @contract 先行順のノードの列からの組み立て: 保存の形から読んだ、深さ優先の先行順に並べたノード(識別子・親の識別子・中身)の列から、木の不変条件を確認してゲームオブジェクトの木を作る工程。受け取るのはノードの列と次に発行する識別子、返すのは木か作れない理由である。
// 兄弟の順は、列に現れた順である。親が、それより前に現れた祖先の列(根から直前のノードまでの経路)にあることを確認すると、先行順であることと閉路が無いことの両方が分かる。

use std::collections::BTreeMap;

use super::{ゲームオブジェクトの木, ゲームオブジェクトの木の生成Error, 木のノード};
use crate::{ゲームオブジェクト, ゲームオブジェクトの識別子};

// @proof 先行順のノードとは、保存の形の木の部分の1件(識別子・親の識別子・中身)のことである。
pub(crate) struct 先行順のノード {
    pub(crate) 識別子: ゲームオブジェクトの識別子,
    pub(crate) 親: Option<ゲームオブジェクトの識別子>,
    pub(crate) ゲームオブジェクト: ゲームオブジェクト,
}

impl ゲームオブジェクトの木 {
    // @explain @contract 先行順のノードの列と次に発行する識別子から、木の不変条件(根・親・閉路・深さ・ノードの数・識別子の範囲)を確認して木を作る。
    pub(crate) fn try_from先行順のノードlist(ノードlist: Vec<先行順のノード>, 次に発行する識別子: ゲームオブジェクトの識別子) -> Result<Self, ゲームオブジェクトの木の生成Error> {
        if ノードlist.len() > Self::ノードの数の上限 {
            return Err(ゲームオブジェクトの木の生成Error::ノードが多すぎる { ノードの数: ノードlist.len() });
        }
        let mut ノードiter = ノードlist.into_iter();
        let Some(根) = ノードiter
            .next()
            .filter(|根| 根.識別子 == ゲームオブジェクトの識別子::根 && 根.親.is_none() && matches!(根.ゲームオブジェクト, ゲームオブジェクト::整理用(_)))
        else {
            return Err(ゲームオブジェクトの木の生成Error::先頭が根でない);
        };
        check次に発行する識別子より小さいか(根.識別子, 次に発行する識別子)?;
        let mut 子listmap: BTreeMap<ゲームオブジェクトの識別子, Vec<ゲームオブジェクトの識別子>> = BTreeMap::from([(根.識別子, Vec::new())]);
        let mut 親と中身list = vec![(根.識別子, None, 根.ゲームオブジェクト)];
        let mut 祖先の経路 = vec![根.識別子];
        for ノード in ノードiter {
            check次に発行する識別子より小さいか(ノード.識別子, 次に発行する識別子)?;
            let Some(親) = ノード.親.filter(|親| 祖先の経路.contains(親)) else {
                return Err(ゲームオブジェクトの木の生成Error::親が先行順の祖先に無い { 識別子: ノード.識別子 });
            };
            while 祖先の経路.last() != Some(&親) {
                祖先の経路.pop();
            }
            if 祖先の経路.len() > Self::深さの上限 {
                return Err(ゲームオブジェクトの木の生成Error::深すぎる { 識別子: ノード.識別子 });
            }
            if 子listmap.insert(ノード.識別子, Vec::new()).is_some() {
                return Err(ゲームオブジェクトの木の生成Error::識別子が重なる { 識別子: ノード.識別子 });
            }
            子listmap.entry(親).or_default().push(ノード.識別子);
            祖先の経路.push(ノード.識別子);
            親と中身list.push((ノード.識別子, Some(親), ノード.ゲームオブジェクト));
        }
        let ノードmap = 親と中身list
            .into_iter()
            .map(|(識別子, 親, ゲームオブジェクト)| {
                let 子list = 子listmap.remove(&識別子).unwrap_or_default();
                if !子list.is_empty() && !ゲームオブジェクト.子を持てるか() {
                    return Err(ゲームオブジェクトの木の生成Error::子を持てない親(識別子));
                }
                Ok((識別子, 木のノード::from親と子listとゲームオブジェクト(親, 子list, ゲームオブジェクト)))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self::fromノードmapと次に発行する識別子(ノードmap, 次に発行する識別子))
    }
}

fn check次に発行する識別子より小さいか(識別子: ゲームオブジェクトの識別子, 次に発行する識別子: ゲームオブジェクトの識別子) -> Result<(), ゲームオブジェクトの木の生成Error> {
    if 識別子 >= 次に発行する識別子 {
        return Err(ゲームオブジェクトの木の生成Error::識別子が次に発行する識別子以上 { 識別子, 次に発行する識別子 });
    }
    Ok(())
}
