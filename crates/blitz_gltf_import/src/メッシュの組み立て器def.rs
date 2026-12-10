//! メッシュの組み立て器: メッシュのプリミティブを順に足し、位置がちょうど同じ頂点を1つにまとめ、潰れた三角形を捨てて、仕上がったメッシュにする。

use std::collections::{hash_map::Entry, HashMap};

use crate::{仕上がったメッシュ, 知らせの集め手, 読んだプリミティブ};

/// メッシュの組み立て器とは、プリミティブをまたいで位置が値として等しい(f32 の等しさ。+0 と −0 は等しい)頂点を1つにまとめながら、三角形を貯める可変の作業用の値のことである。距離の許容は置かない。
/// 頂点の番号は、まとめた頂点が初めて現れた順である。UV は、まとめる前の頂点の値を、その頂点を使う面の角の値として持つ。
#[derive(Debug, Default)]
pub(crate) struct メッシュの組み立て器 {
    頂点の添字map: HashMap<[u32; 3], usize>,
    位置list: Vec<[f32; 3]>,
    面list: Vec<[usize; 3]>,
    角のuvlist: Vec<[Option<[f32; 2]>; 3]>,
    面の材質list: Vec<Option<usize>>,
    まとめた頂点の数: usize,
    同じ頂点を2回使う面の数: usize,
    面積が0の面の数: usize,
}

impl メッシュの組み立て器 {
    /// プリミティブの三角形を足す。同じ頂点を2回使う三角形と面積が0の三角形は捨てて数える。
    pub(crate) fn プリミティブを足す(&mut self, プリミティブ: &読んだプリミティブ, gltfの材質の番号: Option<usize>) {
        let 添字list: Vec<usize> = プリミティブ.位置list().iter().map(|位置| self.頂点の添字を得る(*位置)).collect();
        for 三つ in プリミティブ.三角形list() {
            let 三つの添字 = 三つ.map(|頂点| usize::try_from(頂点).ok().and_then(|添字| 添字list.get(添字).copied()));
            let [Some(a), Some(b), Some(c)] = 三つの添字 else {
                continue;
            };
            if a == b || b == c || a == c {
                self.同じ頂点を2回使う面の数 += 1;
            } else if self.面積が0か([a, b, c]) {
                self.面積が0の面の数 += 1;
            } else {
                self.面list.push([a, b, c]);
                self.角のuvlist.push(三つ.map(|頂点| プリミティブ.uvlist().and_then(|uv| usize::try_from(頂点).ok().and_then(|添字| uv.get(添字).copied()))));
                self.面の材質list.push(gltfの材質の番号);
            }
        }
    }

    /// 三角形がなければ None を返す。あれば、どの三角形からも使われない頂点を除き、頂点の番号の順を保って詰めたメッシュにする。まとめた数と捨てた数は、集め手へ足す。
    pub(crate) fn 仕上げる(self, 集め手: &mut 知らせの集め手) -> Option<仕上がったメッシュ> {
        集め手.同じ頂点を2回使う面の数を足す(self.同じ頂点を2回使う面の数);
        集め手.面積が0の面の数を足す(self.面積が0の面の数);
        集め手.まとめた頂点の数を足す(self.まとめた頂点の数);
        if self.面list.is_empty() {
            return None;
        }
        let mut 使われたか = vec![false; self.位置list.len()];
        self.面list.iter().flatten().for_each(|添字| 使われたか[*添字] = true);
        let mut 詰めた添字list = Vec::with_capacity(self.位置list.len());
        let mut 使った数 = 0;
        for 使われた in &使われたか {
            詰めた添字list.push(使った数);
            使った数 += usize::from(*使われた);
        }
        let 位置list = self.位置list.iter().zip(&使われたか).filter(|(_, 使われた)| **使われた).map(|(位置, _)| *位置).collect();
        let 面list = self.面list.iter().map(|面| 面.map(|添字| 詰めた添字list[添字])).collect();
        Some(仕上がったメッシュ::from材料(位置list, 面list, self.角のuvlist, self.面の材質list))
    }

    // 位置に当たる頂点の添字。初めて現れる位置なら、新しい頂点にする。+0 と −0 は、足して符号を揃えてから同じ値として扱う。
    fn 頂点の添字を得る(&mut self, 位置: [f32; 3]) -> usize {
        let 鍵 = 位置.map(|成分| (成分 + 0.0).to_bits());
        match self.頂点の添字map.entry(鍵) {
            Entry::Occupied(既にある) => {
                self.まとめた頂点の数 += 1;
                *既にある.get()
            }
            Entry::Vacant(新しい) => {
                let 添字 = self.位置list.len();
                新しい.insert(添字);
                self.位置list.push(位置);
                添字
            }
        }
    }

    // 外積がちょうど0の三角形(3つの位置が1直線上にあるか、重なる)か。差と積は倍精度で求める。
    fn 面積が0か(&self, [a, b, c]: [usize; 3]) -> bool {
        let 差 = |始め: usize, 終わり: usize| [0, 1, 2].map(|軸| f64::from(self.位置list[終わり][軸]) - f64::from(self.位置list[始め][軸]));
        let [ab, ac] = [差(a, b), 差(a, c)];
        let 外積 = [ab[1] * ac[2] - ab[2] * ac[1], ab[2] * ac[0] - ab[0] * ac[2], ab[0] * ac[1] - ab[1] * ac[0]];
        外積.iter().all(|成分| *成分 == 0.0)
    }
}
