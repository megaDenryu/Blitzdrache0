//! 識別子で追う面の角: 今のメッシュの面の角ごとに、控えた形の、面の識別子と角の頂点の識別子が同じ面の角の UV を探す計算(判断6の第1段階)。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 入力(UV の層と今のメッシュ)から答え(今の面の角の並び順の、識別子で追えた UV の列)を返す1つの計算である。
//! 控えた形の面の識別子は重ならず、1つの面は同じ頂点を角に2回使わないので、面の角は面の識別子と角の頂点の識別子の組で1つに決まる。控えの面は、まず今の面と同じ位置の面を見て、識別子が違うときだけ面の識別子の表(初めて要るときに作る)で探す。下の層が面を末尾へ足すか一部の角を付け替えるドラッグでは、ほとんどの面が同じ位置で見つかり、面の角の数だけの表を毎フレーム作らないためである。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断6。

use blitz_design::MEntity;

use super::UVの層;
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{位相つきのメッシュ, 面の角のUV, 面の識別子};

impl UVの層 {
    // 今のメッシュの面の角の並び順に、控えの同じ面の角の UV を並べる。控えに無い面の角は None である。
    pub(super) fn calc識別子で追えたuvlist(&self, 入力: &位相つきのメッシュ) -> Vec<Option<面の角のUV>> {
        let 控えの面list = self.形().面list();
        let 控えの面の最初の角list: Vec<usize> = crate::段の時間の計測足場::測る!("UV 控えの表", 控えの面list
            .iter()
            .scan(0_usize, |次の添字, 面| {
                let 最初の角 = *次の添字;
                *次の添字 += 面.角の頂点list().len();
                Some(最初の角)
            })
            .collect());
        let mut 面の添字map: Option<識別子を鍵にするMap<&面の識別子, usize>> = None;
        let mut 追えたuvlist = Vec::with_capacity(self.uvlist().len());
        for (添字, 面) in 入力.面list().iter().enumerate() {
            let 控えの添字 = match 控えの面list.get(添字) {
                Some(控えの面) if 控えの面.識別子() == 面.識別子() => Some(添字),
                Some(_) | None => 面の添字map
                    .get_or_insert_with(|| crate::段の時間の計測足場::測る!("UV 控えの表", 控えの面list.iter().enumerate().map(|(添字, 控えの面)| (控えの面.識別子(), 添字)).collect()))
                    .get(面.識別子())
                    .copied(),
            };
            for (角の位置, 角) in 面.角list().iter().enumerate() {
                let 頂点 = 入力.頂点(*角).識別子();
                追えたuvlist.push(控えの添字.and_then(|控えの添字| {
                    let 控えの角list = 控えの面list[控えの添字].角の頂点list();
                    let 控えの角の位置 = if 控えの角list.get(角の位置) == Some(頂点) {
                        Some(角の位置)
                    } else {
                        控えの角list.iter().position(|控えの頂点| 控えの頂点 == 頂点)
                    };
                    控えの角の位置.map(|位置| self.uvlist()[控えの面の最初の角list[控えの添字] + 位置])
                }));
            }
        }
        追えたuvlist
    }
}
