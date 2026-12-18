//! @explain @contract @see 識別子で追えたUVList: UV の層の写し直しの第1段階(識別子で追う面の角)の答え。今のメッシュの面の角の並び順に、控えの同じ面の角の UV(追えなければ無し)を並べた列。
//! 第2段階では、この列のうち追えない面の角を、位置で写し直す索引で埋める(`calc位置で写し直したuvlist`)。UV の層を適用するとき(全部の元の面で作った索引)も、ドラッグの毎フレーム(UVの写し直しの事前計算で動いた元の面を差し替えた索引)も、どちらもこの同じ計算を通すため、写し直しの規則を2か所に書き分けずに済む。
//! この列は今のメッシュの要素(頂点の識別子と面)だけで決まり、位置に依らない。ドラッグのあいだ要素が変わらなければ、つかんだときに1回作った列を使い回せる。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断6。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置};

use crate::{位相つきのメッシュ, 面の角のUV};

/// @explain 識別子で追えたUVListとは、今のメッシュの面の角の並び順に、控えた形の、面の識別子と角の頂点の識別子が同じ面の角の UV(控えに無ければ無し)を並べた列のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 識別子で追えたUVList(Vec<Option<面の角のUV>>);

impl M不変Data for 識別子で追えたUVList {}
impl MValueObject for 識別子で追えたUVList {}

impl 識別子で追えたUVList {
    // @contract 前提: 列は今のメッシュの面の角の並び順である。
    pub(super) fn from_uvlist(uvlist: Vec<Option<面の角のUV>>) -> Self {
        Self(uvlist)
    }

    // @explain 全部の面の角を識別子で追えたか。追えたなら、位置で写し直す索引は要らない。
    pub(super) fn try_into全部追えたuvlist(self) -> Result<crate::面の角のUVList, Self> {
        if self.全部追えたか() { Ok(self.0.into_iter().flatten().collect()) } else { Err(self) }
    }

    // @explain @contract 今のメッシュの面の角の並び順に、控えの同じ面の角の UV(追えなければ無し)を並べた列。
    pub(super) fn uvlist(&self) -> &[Option<面の角のUV>] {
        &self.0
    }

    pub(super) fn 全部追えたか(&self) -> bool {
        self.0.iter().all(Option::is_some)
    }

    // @explain @contract 今のメッシュの面の角の並び順の UV の列を返す。識別子で追えた面の角はその値を使い、追えない面の角を1つでも持つ今の面だけ、写し直す関数で写し直す。写し直す関数は、今の面の角の位置と、追えない面の角の位置(対象)を受け、対象ごとの UV を返す(元の面が無いか、表と裏が逆なら None。そのときは未設定にする)。
    // 前提: 今のメッシュは、この列を作ったメッシュと要素が同じである。
    pub(super) fn calc位置で写し直したuvlist(&self, 今の入力: &位相つきのメッシュ, 写し直す: impl Fn(&[位置<ローカル>], &[位置<ローカル>]) -> Option<Vec<面の角のUV>>) -> Vec<面の角のUV> {
        let mut 面の角のuvlist = Vec::with_capacity(self.0.len());
        // @explain 面ごとに確保しないよう、角の位置と写し直す位置の列を使い回す。
        let mut 角の位置list = Vec::new();
        let mut 写し直す位置list = Vec::new();
        let mut 面の最初の角の添字 = 0;
        for 面 in 今の入力.面list() {
            let 角の数 = 面.角list().len();
            let 追えた値list = &self.0[面の最初の角の添字..面の最初の角の添字 + 角の数];
            面の最初の角の添字 += 角の数;
            if 追えた値list.iter().all(Option::is_some) {
                面の角のuvlist.extend(追えた値list.iter().flatten());
                continue;
            }
            角の位置list.clear();
            角の位置list.extend(面.角list().iter().map(|角| 今の入力.頂点list().頂点(*角).位置()));
            写し直す位置list.clear();
            写し直す位置list.extend(角の位置list.iter().zip(追えた値list).filter(|(_, 追えた値)| 追えた値.is_none()).map(|(位置, _)| *位置));
            let 写し直した値list = 写し直す(&角の位置list, &写し直す位置list).unwrap_or_else(|| vec![面の角のUV::未設定; 写し直す位置list.len()]);
            let mut 写し直した値iter = 写し直した値list.into_iter();
            for 追えた値 in 追えた値list {
                let 値 = match 追えた値 {
                    Some(値) => *値,
                    None => match 写し直した値iter.next() {
                        Some(値) => 値,
                        None => panic!("「写し直した UV の数が追えない面の角の数と等しい」という不変条件が破れている"),
                    },
                };
                面の角のuvlist.push(値);
            }
        }
        面の角のuvlist
    }

    // @explain @contract 写し直した UV の列のうち、控えで `置いた` だった値を持ち越せずに未設定になった面の角の数。識別子で追えなかったうえに写し直せなかった面の角を数える(控えの値が未設定だった面の角は数えない)。
    // 前提: 写し直した列は、この列と同じ面の角の並び順である。
    pub(super) fn calc失ったuvの数(&self, 写し直したuvlist: &[面の角のUV]) -> usize {
        写し直したuvlist.iter().zip(&self.0).filter(|(値, 追えた値)| **値 == 面の角のUV::未設定 && **追えた値 != Some(面の角のUV::未設定)).count()
    }
}
