//! @explain またいだ鏡の像を元に戻す。共有される由来は一度だけたどる。剥がした像の層は、結果と一緒に外側の像から内側の像の順で返す。
//! 由来の中の元の要素から作った要素(押し出しや面取りで作った要素)は、元の要素のどれかが像を剥がされたなら変わる。剥がした層は、像を剥がした最初の元の要素のものを返す。
use super::またいだ鏡像の層def::またいだ鏡像の層;
use super::像を剥がした要素def::像を剥がした要素;
use super::当て先の書き換えdef::当て先の書き換え;
use crate::{元の要素, 層の識別子, 辺の両端, 面の役, 面の由来, 面の識別子, 頂点の役, 頂点の由来, 頂点の識別子};

impl<'層> 当て先の書き換え<'層> {
    pub(crate) fn from層list(層list: &'層 [またいだ鏡像の層<'層>]) -> Self {
        Self { 層list, ..Self::default() }
    }

    // @explain またいだ鏡像の層のうち、渡した識別子の層。
    fn find像の層(&self, 層: &層の識別子) -> Option<&'層 またいだ鏡像の層<'層>> {
        let 層list: &'層 [またいだ鏡像の層<'層>] = self.層list;
        層list.iter().find(|像の層| 像の層.識別子() == 層)
    }

    fn 元の要素の像を剥がす(&mut self, 元: &元の要素) -> 像を剥がした要素<'層, 元の要素> {
        match 元 {
            元の要素::面(面) => self.面の像を剥がす(面).要素を写す(元の要素::面),
            元の要素::頂点(頂点) => self.頂点の像を剥がす(頂点).要素を写す(元の要素::頂点),
            元の要素::辺(辺) => self.辺の像を剥がす(辺).要素を写す(元の要素::辺),
        }
    }

    fn 元の要素listの像を剥がす(&mut self, 元list: &[元の要素]) -> 像を剥がした要素<'層, Vec<元の要素>> {
        let mut 新しい元list = Vec::with_capacity(元list.len());
        let mut 剥がした像の層list = Vec::new();
        for 元 in 元list {
            let 移した = self.元の要素の像を剥がす(元);
            if 剥がした像の層list.is_empty() {
                剥がした像の層list.extend_from_slice(移した.剥がした像の層list());
            }
            新しい元list.push(移した.into要素());
        }
        像を剥がした要素::from要素と剥がした像の層list(新しい元list, 剥がした像の層list)
    }

    pub(crate) fn 辺を元の側へ移す(&mut self, 元: &辺の両端) -> 辺の両端 {
        self.辺の像を剥がす(元).into要素()
    }

    fn 辺の像を剥がす(&mut self, 元: &辺の両端) -> 像を剥がした要素<'層, 辺の両端> {
        let 小さい方 = self.頂点の像を剥がす(元.小さい方の端());
        let 大きい方 = self.頂点の像を剥がす(元.大きい方の端());
        let 剥がした側 = if 小さい方.剥がした像の層list().is_empty() {
            大きい方.剥がした像の層list()
        } else {
            小さい方.剥がした像の層list()
        };
        let 剥がした像の層list = 剥がした側.to_vec();
        // @explain @contract 両端が同じになる辺には移せる当て先がない。元の参照を残し、通常の当て直しへ渡す。
        match 辺の両端::try_from両端の頂点(小さい方.into要素(), 大きい方.into要素()) {
            Ok(移した辺) => 像を剥がした要素::from要素と剥がした像の層list(移した辺, 剥がした像の層list),
            Err(_) => 像を剥がした要素::from剥がさなかった要素(元.clone()),
        }
    }

    pub(crate) fn 頂点を元の側へ移す(&mut self, 元: &頂点の識別子) -> 頂点の識別子 {
        self.頂点の像を剥がす(元).into要素()
    }

    pub(crate) fn 頂点の像を剥がす(&mut self, 元: &頂点の識別子) -> 像を剥がした要素<'層, 頂点の識別子> {
        if let Some(済み) = self.頂点map.get(元) {
            return 済み.clone();
        }
        let 由来 = 元.由来();
        let 元list = 由来.元の要素list();
        let 結果 = match (由来.役(), 元list, self.find像の層(&由来.生成操作().層())) {
            (頂点の役::鏡の像, [元の要素::頂点(映す前)], Some(像の層)) => {
                if 映す前.由来().生成操作() == 由来.生成操作() {
                    像を剥がした要素::from剥がさなかった要素(元.clone())
                } else {
                    self.頂点の像を剥がす(映す前).with外側の像の層を足した(像の層)
                }
            }
            _ => {
                let 移した = self.元の要素listの像を剥がす(元list);
                if 移した.要素().as_slice() == 元list {
                    像を剥がした要素::from剥がさなかった要素(元.clone())
                } else {
                    移した.要素を写す(|新しい元| 頂点の識別子::from由来(頂点の由来::from生成操作と元の要素と役(由来.生成操作(), 新しい元, *由来.役())))
                }
            }
        };
        self.頂点map.insert(元.clone(), 結果.clone());
        結果
    }

    pub(crate) fn 面を元の側へ移す(&mut self, 元: &面の識別子) -> 面の識別子 {
        self.面の像を剥がす(元).into要素()
    }

    pub(crate) fn 面の像を剥がす(&mut self, 元: &面の識別子) -> 像を剥がした要素<'層, 面の識別子> {
        if let Some(済み) = self.面map.get(元) {
            return 済み.clone();
        }
        let 由来 = 元.由来();
        let 元list = 由来.元の要素list();
        let 結果 = match (由来.役(), 元list, self.find像の層(&由来.生成操作().層())) {
            (面の役::鏡の像, [元の要素::面(映す前)], Some(像の層)) => {
                if 映す前.由来().生成操作() == 由来.生成操作() {
                    像を剥がした要素::from剥がさなかった要素(元.clone())
                } else {
                    self.面の像を剥がす(映す前).with外側の像の層を足した(像の層)
                }
            }
            _ => {
                let 移した = self.元の要素listの像を剥がす(元list);
                if 移した.要素().as_slice() == 元list {
                    像を剥がした要素::from剥がさなかった要素(元.clone())
                } else {
                    移した.要素を写す(|新しい元| 面の識別子::from由来(面の由来::from生成操作と元の要素と役(由来.生成操作(), 新しい元, *由来.役())))
                }
            }
        };
        self.面map.insert(元.clone(), 結果.clone());
        結果
    }
}
