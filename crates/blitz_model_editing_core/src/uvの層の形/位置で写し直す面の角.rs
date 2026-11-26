//! 位置で写し直す面の角: 面の角の識別子で控えから追えなかった面の角の UV を、控えた形の面の上の位置から写し直す計算(判断6の第2段階)。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 入力(UV の層・今のメッシュ・識別子で追えた値)から答え(今の面の角の UV の列)を返す1つの計算である。
//! 追えない面の角を持つ今の面ごとに、面の角の値補間で一番近い元の面を1つ決め、その面の上の最近点の重心座標で UV を混ぜる。元の面が無いときと、元の面と今の面の表と裏が逆のときは未設定にする。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断6。

use super::UVの層;
use crate::位置による写し直し::面の角の値補間;
use crate::{位相つきのメッシュ, 面の角のUV};

impl UVの層 {
    // 今のメッシュの面の角の並び順の UV の列を返す。識別子で追えた面の角はその値を使い、追えない面の角は位置で写し直す。索引は、追えない面の角が1つでもあるときだけ作る。
    // 前提: 識別子で追えた値の列の長さが、今のメッシュの面の角の数に等しい。
    pub(super) fn calc位置で写し直した面の角のuvlist(&self, 今: &位相つきのメッシュ, 識別子で追えたuvlist: &[Option<面の角のUV>]) -> Vec<面の角のUV> {
        let mut 補間 = None;
        let mut 面の角のuvlist = Vec::with_capacity(識別子で追えたuvlist.len());
        // 面ごとに確保しないよう、角の位置と写し直す位置の列を使い回す。
        let mut 角の位置list = Vec::new();
        let mut 写し直す位置list = Vec::new();
        let mut 面の最初の角の添字 = 0;
        for 面 in 今.面list() {
            let 角の数 = 面.角list().len();
            let 追えた値list = &識別子で追えたuvlist[面の最初の角の添字..面の最初の角の添字 + 角の数];
            面の最初の角の添字 += 角の数;
            if 追えた値list.iter().all(Option::is_some) {
                面の角のuvlist.extend(追えた値list.iter().flatten());
                continue;
            }
            let 補間 = 補間.get_or_insert_with(|| crate::段の時間の計測足場::測る!("UV 索引を作る", 面の角の値補間::from_uvの層(self, 今.頂点list())));
            角の位置list.clear();
            角の位置list.extend(面.角list().iter().map(|角| 今.頂点(*角).位置()));
            写し直す位置list.clear();
            写し直す位置list.extend(角の位置list.iter().zip(追えた値list).filter(|(_, 追えた値)| 追えた値.is_none()).map(|(位置, _)| *位置));
            let 写し直した値list = crate::段の時間の計測足場::測る!("UV calc今の面のuvlist", 補間.calc今の面のuvlist(&角の位置list, &写し直す位置list)).unwrap_or_else(|| vec![面の角のUV::未設定; 写し直す位置list.len()]);
            let mut 写し直した値iter = 写し直した値list.into_iter();
            for 追えた値 in 追えた値list {
                let 値 = match 追えた値 {
                    Some(値) => *値,
                    None => match 写し直した値iter.next() {
                        Some(値) => 値,
                        None => panic!("写し直した UV の数は、追えない面の角の数に等しい不変条件が破れている"),
                    },
                };
                面の角のuvlist.push(値);
            }
        }
        面の角のuvlist
    }
}
