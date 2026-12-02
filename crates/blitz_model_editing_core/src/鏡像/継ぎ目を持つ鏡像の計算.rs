//! 残る形と、その頂点を共有するか個別に映して作る像を組み立てる。
use super::前に適用した鏡像def::前に適用した鏡像;
use super::由来から引く鏡の像def::由来から引く鏡の像;
use super::鏡面で切った頂点def::鏡面で切った頂点列;
use crate::{
    位相つきのメッシュ, 元の要素, 層の状態, 層の計算の結果, 層の識別子, 操作のメッシュの組み立て器, 要素の引き継ぎ, 要素の生成操作, 鏡像の設定, 面の役, 面の由来, 面の識別子, 頂点の識別子
};
use blitz_design::MEntity;
use std::sync::Arc;

impl 鏡像の設定 {
    pub(crate) fn apply鏡像の層(&self, 入力: &Arc<位相つきのメッシュ>, 層: 層の識別子, 前: Option<前に適用した鏡像<'_>>) -> 層の計算の結果 {
        if let Some(停止) = 層の計算の結果::find大きさの上限で止めた結果(入力, self.calc出力の頂点数の上限(入力)) {
            return 停止;
        }
        match self.find鏡像の出力(入力, 層, 前) {
            Some(出力) => 層の計算の結果::from共有メッシュと状態(Arc::new(出力), 層の状態::当てた),
            None => 層の計算の結果::from入力のまま(入力, 層の状態::当て先の全部を失った),
        }
    }

    pub(super) fn find鏡像の出力(&self, 入力: &位相つきのメッシュ, 層: 層の識別子, 前: Option<前に適用した鏡像<'_>>) -> Option<位相つきのメッシュ> {
        if self.位置に依らない鏡像().is_some() {
            return Some(self.apply前の像を使い回す操作(入力, 層, None));
        }
        let 残り = self.calc鏡面で切った頂点(入力);
        if let Some(前回) = 前
            && self.継ぎ目をつなぐか() == 前回.設定.継ぎ目をつなぐか()
            && self.鏡の面を超えないか() == 前回.設定.鏡の面を超えないか()
            && 入力.要素が同じか(前回.入力)
            // 同じ辺の両端が同じ側に分類されれば、面をまたぐ辺の集合も一致する。
            && 残り.分類が同じか(前回.入力, 前回.設定)
        {
            return Some(self.calc分類が同じ鏡像(入力, 前回, &残り, 層));
        }
        let 操作 = 要素の生成操作::from層(層);
        let 前の像 = 前.map(|前回| 由来から引く鏡の像::from前の出力(前回.出力, 操作)).unwrap_or_default();
        self.find残る面を映した出力(入力, 操作, &残り, &前の像)
    }

    fn find残る面を映した出力(&self, 入力: &位相つきのメッシュ, 操作: 要素の生成操作, 残り: &鏡面で切った頂点列, 前の像: &由来から引く鏡の像<'_>) -> Option<位相つきのメッシュ> {
        let mut 組み立て器 = 操作のメッシュの組み立て器::from入力(入力);
        let 元の番号: Vec<_> = 残り
            .頂点list
            .iter()
            .map(|点| {
                let 元 = 点.由来.識別子(入力, 操作);
                let 番号 = 組み立て器.頂点を足す(元.clone(), 点.位置, 点.由来.引き継ぎ(入力));
                (番号, 元)
            })
            .collect();
        let 像の番号: Vec<_> = 残り
            .頂点list
            .iter()
            .zip(&元の番号)
            .map(|(点, (番号, 元))| {
                if 点.面の上 && self.継ぎ目をつなぐか() {
                    return *番号;
                }
                let 像 = 前の像.頂点map.get(元).copied().cloned().unwrap_or_else(|| 頂点の識別子::from鏡の像(操作, 元.clone()));
                組み立て器.頂点を足す(像, self.calc鏡に映した位置(点.位置), 点.由来.引き継ぎ(入力))
            })
            .collect();
        let mut 映す面 = Vec::new();
        let mut 残る角がある = false;
        for (番号, 面) in 入力.iter面の番号と面() {
            let Some(最初の角) = 面.角list().iter().position(|&角| 残り.残る番号(角).is_some()) else { continue };
            残る角がある = true;
            for 外周 in 残り.calc残る面(入力, 面.角list()) {
                let 角list = 外周.頂点list;
                if 角list.len() < 3 || (self.継ぎ目をつなぐか() && 角list.iter().all(|&点| 点.参照(&残り.頂点list).面の上)) {
                    continue;
                }
                let 元 = if 外周.最初の角.0 != 最初の角 {
                    let 角 = 入力.頂点(面.角list()[外周.最初の角.0]).識別子();
                    let 由来 = 面の由来::from生成操作と元の要素と役(操作, vec![元の要素::面(面.識別子().clone()), 元の要素::頂点(角.clone())], 面の役::鏡で切り分けた欠片);
                    面の識別子::from由来(由来)
                } else {
                    面.識別子().clone()
                };
                組み立て器.面を頂点の番号で足す(元.clone(), 角list.iter().map(|&点| 点.参照(&元の番号).0), 要素の引き継ぎ::写す(番号));
                映す面.push((元, 番号, 角list));
            }
        }
        if !残る角がある && !入力.面list().is_empty() {
            return None;
        }
        for (元, 番号, 角list) in 映す面 {
            let 像 = 前の像.面map.get(&元).copied().cloned().unwrap_or_else(|| 面の識別子::from鏡の像(操作, 元));
            組み立て器.面を頂点の番号で足す(像, 角list.iter().rev().map(|&点| *点.参照(&像の番号)), 要素の引き継ぎ::写す(番号));
        }
        // 開いた境界や重なる面も組める。入力面の角と交差辺は外周を一周する間に一度ずつしか現れない。
        Some(組み立て器.try_into位相つきのメッシュ().unwrap_or_else(|理由| panic!("鏡の切り口は入力の辺ごとに一意で、欠片の角は外周の順に並ぶ: {理由}")))
    }
}
