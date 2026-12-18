//! @explain @coupled 高さ場から等高線を導く計算の第2工程。端点を共有する等値線の線分を繋いで折れ線にする。受け取るのは線分list、返すのは連結した折れ線listである。
//! 計算はブラウザ版の `等値線の線分の連結.ts` と同じであり、端点の一致は0.1ミリメートルの升へ丸めた鍵で判定し、同じ鍵を持つ線分は配列の順に使う。

use std::collections::HashMap;

use super::倍精度の平面の位置def::倍精度の平面の位置;
use super::等値線の線分list::等値線の線分;
use super::等高線def::等高線の形;
use super::連結した折れ線def::連結した折れ線;

// @explain 折れ線への連結とは、線分listと、端点の鍵からその端点を持つ線分の番号への索引と、使った線分の印を持ち、線分を1本ずつ折れ線へ繋いでいく途中の状態のことである。
pub(crate) struct 折れ線への連結<'線分> {
    線分list: &'線分 [等値線の線分],
    端点から線分への索引: HashMap<[u64; 2], Vec<usize>>,
    使った線分: Vec<bool>,
}

impl<'線分> 折れ線への連結<'線分> {
    pub(crate) fn new(線分list: &'線分 [等値線の線分]) -> Self {
        let mut 端点から線分への索引: HashMap<[u64; 2], Vec<usize>> = HashMap::new();
        for (番号, 線分) in 線分list.iter().enumerate() {
            for 端点 in [線分.始点(), 線分.終点()] {
                端点から線分への索引.entry(端点.端点の一致を判定する鍵()).or_default().push(番号);
            }
        }
        Self {
            線分list,
            端点から線分への索引,
            使った線分: vec![false; 線分list.len()],
        }
    }

    // @explain まだ使っていない線分を1本ずつ起点にし、終点の側へ伸ばして始点へ戻れば閉じた線にする。戻らなければ始点の側へも伸ばして開いた線にする。
    pub(crate) fn 折れ線へ連結する(mut self) -> Vec<連結した折れ線> {
        let mut 折れ線list = Vec::new();
        let 線分list = self.線分list;
        for (番号, 線分) in 線分list.iter().enumerate() {
            if self.使った線分[番号] {
                continue;
            }
            self.使った線分[番号] = true;
            let mut 前方 = self.一方向へ伸ばす(線分.終点(), 線分.始点());
            let 閉じた = 前方.last().is_some_and(|最後| 最後.端点の一致を判定する鍵() == 線分.始点().端点の一致を判定する鍵());
            if 閉じた {
                前方.pop();
                let 頂点list = [線分.始点(), 線分.終点()].into_iter().chain(前方).collect();
                折れ線list.push(連結した折れ線::new(頂点list, 等高線の形::閉じた線));
                continue;
            }
            let 後方 = self.一方向へ伸ばす(線分.始点(), 線分.終点());
            let 頂点list = 後方.into_iter().rev().chain([線分.始点(), 線分.終点()]).chain(前方).collect();
            折れ線list.push(連結した折れ線::new(頂点list, 等高線の形::開いた線));
        }
        折れ線list
    }

    // @explain 先端の端点を共有するまだ使っていない線分を辿り、先端の先に続く頂点を順に返す。先端が出発点へ戻ったら止める。
    fn 一方向へ伸ばす(&mut self, 先端: 倍精度の平面の位置, 出発点: 倍精度の平面の位置) -> Vec<倍精度の平面の位置> {
        let mut 続く頂点 = Vec::new();
        let mut 現在 = 先端;
        while 現在.端点の一致を判定する鍵() != 出発点.端点の一致を判定する鍵() {
            let 候補 = self.端点から線分への索引.get(&現在.端点の一致を判定する鍵()).and_then(|番号list| 番号list.iter().copied().find(|番号| !self.使った線分[*番号]));
            let Some(番号) = 候補 else { break };
            self.使った線分[番号] = true;
            let 線分 = self.線分list[番号];
            現在 = if 線分.始点().端点の一致を判定する鍵() == 現在.端点の一致を判定する鍵() {
                線分.終点()
            } else {
                線分.始点()
            };
            続く頂点.push(現在);
        }
        続く頂点
    }
}
