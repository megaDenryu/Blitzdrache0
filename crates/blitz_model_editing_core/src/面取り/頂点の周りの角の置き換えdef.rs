//! @explain @see 頂点の周りの角の置き換え: 頂点の周りの面ごとに、面の中の頂点の角を、面取りの後の角へ置き換えたもの。
//! 参照: `_doc/設計/モデル編集の道具の第2段/任務1bの設計.md` の「決めたこと」の2の、角の置き換えの5つの場合と、面取りの角の面。`_doc/設計/モデル編集のパネルの層の並べ替えと見せ方/任務A2の設計.md` の 2.2(弧の点を角に含める)。

use blitz_design::M不変Data;

use super::面の中の角の置き換えdef::面の中の角の置き換え;
use super::面取りする辺set::面取りする辺Set;
use super::面取りの弧map::面取りの弧Map;
use super::面取りの後の角def::面取りの後の角;
use super::頂点の周りの面の輪def::頂点の周りの面の輪;
use crate::{空でない番号List, 面の番号, 頂点の番号};

// @explain @contract 頂点の周りの角の置き換えとは、頂点の周りの面の輪の順に、面ごとの面の中の角の置き換えを並べたもののことである。どの面の置き換えも空でない。
#[derive(Debug, Clone)]
pub(super) struct 頂点の周りの角の置き換え {
    頂点: 頂点の番号,
    面の置き換えlist: Vec<面の中の角の置き換え>, // 輪の順
}

impl M不変Data for 頂点の周りの角の置き換え {}

impl 頂点の周りの角の置き換え {
    // @explain 頂点の周りの面の輪と、面取りする辺から、面ごとの角の置き換えを作る。
    pub(super) fn from輪と面取りする辺(輪: &頂点の周りの面の輪, 辺set: &面取りする辺Set) -> Self {
        let 角list = 輪.角list();
        let 角の数 = 角list.len();
        let 面の置き換えlist = (0..角の数)
            .map(|位置| 面の中の角の置き換え::from前の角と角と次の角(&角list[(位置 + 角の数 - 1) % 角の数], &角list[位置], &角list[(位置 + 1) % 角の数], 辺set))
            .collect();
        Self { 頂点: 輪.頂点(), 面の置き換えlist }
    }

    // @explain 輪の中心の頂点。
    pub(super) fn 頂点(&self) -> 頂点の番号 {
        self.頂点
    }

    // @explain 面ごとの置き換えを輪の順に並べたもの。
    pub(super) fn 面の置き換えlist(&self) -> &[面の中の角の置き換え] {
        &self.面の置き換えlist
    }

    // @explain @contract 面の中の頂点の角の置き換え。前提: 面は頂点を角に持つ(輪は頂点を角に持つ面を全部持つ)。
    fn 面の置き換え(&self, 面: 面の番号) -> &面の中の角の置き換え {
        match self.面の置き換えlist.iter().find(|置き換え| 置き換え.面() == 面) {
            Some(置き換え) => 置き換え,
            None => panic!("頂点の周りの面の輪は頂点を角に持つ面を全部持つ不変条件が破れている: 頂点{:?}・面{面:?}", self.頂点),
        }
    }

    // @explain 面の中の頂点の角を置き換えた角を、面の角の向きに順に取り出す。面が面取りする辺の端をふさぐ面(弧を挟む辺を持つ)なら、弧の両端の間に弧の点を挟む。
    pub(super) fn iter弧の点を挟んだ角<'a>(&'a self, 面: 面の番号, 弧map: &'a 面取りの弧Map) -> impl Iterator<Item = 面取りの後の角> + 'a {
        self.iter面の置き換えの角(self.面の置き換え(面), 弧map)
    }

    // @explain 頂点を角に残す面が1つでもあるか。無ければ、頂点は面取りで消える。
    pub(super) fn 頂点を残すか(&self) -> bool {
        self.面の置き換えlist.iter().any(|置き換え| 置き換え.角list().contains(&面取りの後の角::元の頂点(self.頂点)))
    }

    // @explain 輪の順で、頂点を角に残す面が途切れずに続く連続区間の数。全部の面が残すときは1つ、どの面も残さないときは0である。
    pub(super) fn 頂点を角に残す面の連続区間の数(&self) -> usize {
        let 残すかlist: Vec<bool> = self.面の置き換えlist.iter().map(|置き換え| 置き換え.角list().contains(&面取りの後の角::元の頂点(self.頂点))).collect();
        if 残すかlist.iter().all(|残すか| *残すか) {
            return 1;
        }
        let 面の数 = 残すかlist.len();
        (0..面の数).filter(|位置| 残すかlist[*位置] && !残すかlist[(位置 + 面の数 - 1) % 面の数]).count()
    }

    // @explain @purpose 面取りの角の面の角。周りの面の置き換え(弧の点を挟んだもの)を輪の順につなぎ、面の出る辺が面取りする辺なら、その辺の弧の点を、その面の最後の角から次の面の最初の角へ向かう順に挟む。こうつなぐと、元の面と面取りの面がどちらもその順の向きに通る輪になるので、逆の順に並べて穴をふさぐ。
    // 輪として隣り合う同じ角と、行って戻る角(面取りする辺の端をふさぐ面が弧の点を持つときにできる)は、面取りの後の面を作るときに除く。
    pub(super) fn calc角の面の角list(&self, 弧map: &面取りの弧Map) -> Vec<面取りの後の角> {
        let mut 角list = Vec::new();
        for 置き換え in &self.面の置き換えlist {
            角list.extend(self.iter面の置き換えの角(置き換え, 弧map));
            let 最後の角 = 角list.last().copied();
            if let (Some(弧), Some(最後の角)) = (弧map.find弧(self.頂点, 置き換え.出る辺()), 最後の角) {
                角list.extend(弧.iter内側の角(最後の角));
            }
        }
        角list.reverse();
        角list
    }

    // @explain 周りの面を輪の順に並べたもの。面取りの角の面と網の面が属性を混ぜる元である。
    pub(super) fn calc周りの面list(&self) -> 空でない番号List<面の番号> {
        let 面list: Vec<面の番号> = self.面の置き換えlist.iter().map(面の中の角の置き換え::面).collect();
        空でない番号List::from先頭と残り(面list[0], 面list[1..].to_vec())
    }

    // @explain 面の置き換えの角を順に取り出し、弧を挟む辺があれば、最初の角の後に、その辺の弧の点を最初の角から2つ目の角へ向かう順に挟む。
    fn iter面の置き換えの角<'a>(&'a self, 置き換え: &'a 面の中の角の置き換え, 弧map: &'a 面取りの弧Map) -> impl Iterator<Item = 面取りの後の角> + 'a {
        let 角list = 置き換え.角list();
        let 挟む弧の点 = 置き換え.弧を挟む辺().map(|辺| 弧map.弧(self.頂点, 辺).iter内側の角(角list[0])).into_iter().flatten();
        角list[..1].iter().copied().chain(挟む弧の点).chain(角list[1..].iter().copied())
    }
}
