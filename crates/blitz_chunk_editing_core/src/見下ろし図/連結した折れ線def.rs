//! @explain @coupled @purpose @rejected 等値線の線分を端点で繋いだ折れ線と、高さ場から等高線を導く計算の第3工程である頂点の間引き。
//! 間引きはブラウザ版の `折れ線の頂点の間引き.ts` と同じダグラス・ポイカー法であり、両端を結ぶ線分からの距離が許容以内の頂点を取り除く。
//! 再帰でなく区間の山で回すのは、頂点が数千に及ぶ長い等値線でも呼び出しの深さに依らないためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{try_to単精度の無次元量, メートル};

use super::倍精度の平面の位置def::倍精度の平面の位置;
use super::等高線def::{等高線, 等高線の形};

// @explain 連結した折れ線とは、端点を共有する等値線の線分を繋いだ頂点listと、始点へ戻って閉じたかの組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 連結した折れ線 {
    頂点list: Vec<倍精度の平面の位置>,
    形: 等高線の形,
}

impl M不変Data for 連結した折れ線 {}
impl MValueObject for 連結した折れ線 {}

impl 連結した折れ線 {
    pub(crate) fn new(頂点list: Vec<倍精度の平面の位置>, 形: 等高線の形) -> Self {
        Self { 頂点list, 形 }
    }

    // @explain 両端を結ぶ線分から許容の距離以内にある頂点を取り除いた折れ線。頂点が2つ以下ならそのままである。
    pub(crate) fn 頂点を間引いた折れ線を返す(self, 許容の距離: f64) -> Self {
        let 頂点の数 = self.頂点list.len();
        if 頂点の数 <= 2 {
            return self;
        }
        let mut 残す = vec![false; 頂点の数];
        残す[0] = true;
        残す[頂点の数 - 1] = true;
        let mut 区間の山 = vec![(0, 頂点の数 - 1)];
        while let Some((始め, 終わり)) = 区間の山.pop() {
            let (始点, 終点) = (self.頂点list[始め], self.頂点list[終わり]);
            let mut 最も遠い頂点: Option<(usize, f64)> = None;
            for 何番目 in 始め + 1..終わり {
                let 距離 = self.頂点list[何番目].線分までの距離(始点, 終点);
                if 距離 > 最も遠い頂点.map_or(0.0, |(_, 最大)| 最大) {
                    最も遠い頂点 = Some((何番目, 距離));
                }
            }
            if let Some((何番目, 距離)) = 最も遠い頂点
                && 距離 > 許容の距離
            {
                残す[何番目] = true;
                区間の山.push((始め, 何番目));
                区間の山.push((何番目, 終わり));
            }
        }
        let 頂点list = self.頂点list.into_iter().zip(残す).filter_map(|(頂点, 残すか)| 残すか.then_some(頂点)).collect();
        Self { 頂点list, ..self }
    }

    // @explain @contract 頂点を間引いた折れ線を、その高さの等高線にする。間引いた頂点が2つ未満なら無い。閉じた折れ線でも頂点が3つ未満なら開いた線にする。
    pub(crate) fn into等高線(self, 許容の距離: f64, 高さ: f64) -> Option<等高線> {
        let 間引いた = self.頂点を間引いた折れ線を返す(許容の距離);
        if 間引いた.頂点list.len() < 2 {
            return None;
        }
        let 形 = if 間引いた.形 == 等高線の形::閉じた線 && 間引いた.頂点list.len() >= 3 {
            等高線の形::閉じた線
        } else {
            等高線の形::開いた線
        };
        let 頂点list = 間引いた.頂点list.iter().map(|頂点| 頂点.to単精度の水平の位置()).collect();
        match try_to単精度の無次元量(高さ).map(|高さ| 等高線::try_new(メートル::new(高さ), 頂点list, 形)) {
            Ok(Ok(線)) => Some(線),
            Ok(Err(失敗)) => panic!("頂点が2つ以上の有限の高さの線は等高線になるという不変条件が破られた: {失敗}"),
            Err(失敗) => panic!("高さ場の範囲の中の高さは単精度に収まるという不変条件が破られた: {失敗}"),
        }
    }
}
