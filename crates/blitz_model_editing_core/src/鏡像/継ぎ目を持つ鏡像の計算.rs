//! 残る形と、その頂点を共有するか個別に映して作る像を組み立てる。
use std::sync::Arc;
use blitz_design::MEntity;
use super::由来から引く鏡の像def::由来から引く鏡の像;
use crate::{位相つきのメッシュ, 元の要素, 層の状態, 層の計算の結果, 層の識別子, 操作のメッシュの組み立て器, 要素の引き継ぎ, 要素の生成操作, 鏡像の設定, 面の役, 面の由来, 面の識別子, 頂点の識別子};

impl 鏡像の設定 {
    pub(crate) fn apply切り落としと継ぎ目(&self, 入力: &Arc<位相つきのメッシュ>, 層: 層の識別子, 前: Option<&位相つきのメッシュ>) -> 層の計算の結果 {
        if let Some(停止) = 層の計算の結果::find大きさの上限で止めた結果(入力, self.calc出力の頂点数の上限(入力)) {
            return 停止;
        }
        match self.find切り落としと継ぎ目の出力(入力, 層, 前) {
            Some(出力) => 層の計算の結果::from共有メッシュと状態(Arc::new(出力), 層の状態::当てた),
            None => 層の計算の結果::from入力のまま(入力, 層の状態::当て先の全部を失った),
        }
    }

    pub(super) fn find切り落としと継ぎ目の出力(&self, 入力: &位相つきのメッシュ, 層: 層の識別子, 前: Option<&位相つきのメッシュ>) -> Option<位相つきのメッシュ> {
        let 操作 = 要素の生成操作::from層(層);
        let 前の像 = 前.map(|出力| 由来から引く鏡の像::from前の出力(出力, 操作)).unwrap_or_default();
        let 残り = self.calc鏡面で切った頂点(入力, 操作);
        let mut 組み立て器 = 操作のメッシュの組み立て器::from入力(入力);
        let 元の番号: Vec<_> = 残り.頂点list.iter().map(|点| 組み立て器.頂点を足す(点.識別子.clone(), 点.位置, 点.引き継ぎ.clone())).collect();
        let 像の番号: Vec<_> = 残り.頂点list.iter().zip(&元の番号).map(|(点, &元)| {
            if 点.面の上 && self.継ぎ目をつなぐか() { return 元; }
            let 像 = 前の像.頂点map.get(&点.識別子).copied().cloned().unwrap_or_else(|| 頂点の識別子::from鏡の像(操作, 点.識別子.clone()));
            組み立て器.頂点を足す(像, self.calc鏡に映した位置(点.位置), 点.引き継ぎ.clone())
        }).collect();
        let mut 映す面 = Vec::new();
        for (番号, 面) in 入力.iter面の番号と面() {
            let mut 元の面を足した = false;
            for 外周 in 残り.calc残る面(入力, 面.角list()) {
                let 角list = 外周.頂点list;
                if 角list.len() < 3 || (self.継ぎ目をつなぐか() && 角list.iter().all(|&点| 残り.頂点list[点].面の上)) {
                    continue;
                }
                let 元 = if 元の面を足した {
                    let 角 = 入力.頂点(面.角list()[外周.最初の角]).識別子();
                    let 由来 = 面の由来::from生成操作と元の要素と役(操作, vec![元の要素::面(面.識別子().clone()), 元の要素::頂点(角.clone())], 面の役::鏡で切り分けた欠片);
                    面の識別子::from由来(由来)
                } else {
                    元の面を足した = true;
                    面.識別子().clone()
                };
                組み立て器.面を頂点の番号で足す(元.clone(), 角list.iter().map(|&点| 元の番号[点]), 要素の引き継ぎ::写す(番号));
                映す面.push((元, 番号, 角list));
            }
        }
        if 映す面.is_empty() { return None; }
        for (元, 番号, 角list) in 映す面 {
            let 像 = 前の像.面map.get(&元).copied().cloned().unwrap_or_else(|| 面の識別子::from鏡の像(操作, 元));
            組み立て器.面を頂点の番号で足す(像, 角list.iter().rev().map(|&点| 像の番号[点]), 要素の引き継ぎ::写す(番号));
        }
        Some(組み立て器.try_into位相つきのメッシュ().unwrap_or_else(|理由| panic!("鏡の切り口は入力の辺ごとに一意で、欠片の角は外周の順に並ぶ: {理由}")))
    }
}
