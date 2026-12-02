//! またいだ鏡の像を元に戻す。共有される由来は一度だけたどる。
use super::当て先の書き換えdef::当て先の書き換え;
use crate::{元の要素, 層の識別子, 辺の両端, 面の役, 面の由来, 面の識別子, 頂点の役, 頂点の由来, 頂点の識別子};

impl<'層> 当て先の書き換え<'層> {
    pub(crate) fn from層list(層list: &'層 [層の識別子]) -> Self {
        Self { 層list, ..Self::default() }
    }

    fn 元の要素を元の側へ移す(&mut self, 元: &元の要素) -> 元の要素 {
        match 元 {
            元の要素::面(面) => 元の要素::面(self.面を元の側へ移す(面)),
            元の要素::頂点(頂点) => 元の要素::頂点(self.頂点を元の側へ移す(頂点)),
            元の要素::辺(辺) => 元の要素::辺(self.辺を元の側へ移す(辺)),
        }
    }

    pub(crate) fn 辺を元の側へ移す(&mut self, 元: &辺の両端) -> 辺の両端 {
        let 一方 = self.頂点を元の側へ移す(元.小さい方の端());
        let 他方 = self.頂点を元の側へ移す(元.大きい方の端());
        // 両端が同じになる辺には移せる当て先がない。元の参照を残し、通常の当て直しへ渡す。
        辺の両端::try_from両端の頂点(一方, 他方).unwrap_or_else(|_| 元.clone())
    }

    pub(crate) fn 頂点を元の側へ移す(&mut self, 元: &頂点の識別子) -> 頂点の識別子 {
        if let Some(済み) = self.頂点map.get(元) {
            return 済み.clone();
        }
        let 由来 = 元.由来();
        let 元list = 由来.元の要素list();
        let 結果 = match (由来.役(), 元list) {
            (頂点の役::鏡の像, [元の要素::頂点(映す前)]) if self.層list.contains(&由来.生成操作().層()) => {
                if 映す前.由来().生成操作() == 由来.生成操作() {
                    元.clone()
                } else {
                    self.頂点を元の側へ移す(映す前)
                }
            }
            _ => {
                let 新しい元: Vec<_> = 元list.iter().map(|要素| self.元の要素を元の側へ移す(要素)).collect();
                if 新しい元 == 元list {
                    元.clone()
                } else {
                    頂点の識別子::from由来(頂点の由来::from生成操作と元の要素と役(由来.生成操作(), 新しい元, *由来.役()))
                }
            }
        };
        self.頂点map.insert(元.clone(), 結果.clone());
        結果
    }

    pub(crate) fn 面を元の側へ移す(&mut self, 元: &面の識別子) -> 面の識別子 {
        if let Some(済み) = self.面map.get(元) {
            return 済み.clone();
        }
        let 由来 = 元.由来();
        let 元list = 由来.元の要素list();
        let 結果 = match (由来.役(), 元list) {
            (面の役::鏡の像, [元の要素::面(映す前)]) if self.層list.contains(&由来.生成操作().層()) => {
                if 映す前.由来().生成操作() == 由来.生成操作() {
                    元.clone()
                } else {
                    self.面を元の側へ移す(映す前)
                }
            }
            _ => {
                let 新しい元: Vec<_> = 元list.iter().map(|要素| self.元の要素を元の側へ移す(要素)).collect();
                if 新しい元 == 元list {
                    元.clone()
                } else {
                    面の識別子::from由来(面の由来::from生成操作と元の要素と役(由来.生成操作(), 新しい元, *由来.役()))
                }
            }
        };
        self.面map.insert(元.clone(), 結果.clone());
        結果
    }
}
