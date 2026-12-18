//! @purpose @explain 前の鏡の像: 同じ鏡像の層が前に計算したときの入力と出力から、今の入力の要素を映した要素の識別子を探して使い回す材料。
//! 鏡の像の識別子は、元の要素の識別子と層だけで決まる値なので、前に映したときと同じ識別子の元の要素には、前に作った像の識別子(同じ `Arc`)をそのまま使える。下の層が要素を作り直すドラッグで、鏡の像の識別子を、毎フレーム領域の確保とハッシュの計算から作り直さないためである。

use std::cell::OnceCell;

use blitz_design::MEntity;

use super::鏡の出力の並び順::calc出力での鏡の像の添字;
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{位相つきのメッシュ, 層の計算の結果, 面の識別子, 頂点の識別子};

/// @proof @contract @coupled 前の鏡の像とは、同じ鏡像の層が前に計算したときの入力と出力のメッシュと、前の入力の要素の識別子から添字を探す表(初めて要るときに作る)の組のことである。
/// 前提: 前の出力は、前の入力をこの層の鏡で映した出力であり、頂点と面は `鏡の出力の並び順` で並ぶ。呼び出し元(`前に計算した同じ層`)が、前の結果を作った操作が鏡であり、かつ状態が「当てた」であることを確認してから作る。
pub(crate) struct 前の鏡の像<'前> {
    入力: &'前 位相つきのメッシュ,
    出力: &'前 位相つきのメッシュ,
    頂点の添字map: OnceCell<識別子を鍵にするMap<&'前 頂点の識別子, usize>>, // 前の入力の頂点の識別子から、前の入力の中の添字
    面の添字map: OnceCell<識別子を鍵にするMap<&'前 面の識別子, usize>>,     // 前の入力の面の識別子から、前の入力の中の添字
}

impl<'前> 前の鏡の像<'前> {
    // @explain 前の入力のメッシュと、前の結果から作る。
    pub(crate) fn from入力と結果(入力: &'前 位相つきのメッシュ, 結果: &'前 層の計算の結果) -> Self {
        Self {
            入力,
            出力: 結果.メッシュ(),
            頂点の添字map: OnceCell::new(),
            面の添字map: OnceCell::new(),
        }
    }

    // @explain 今の入力の添字にある頂点(`元`)を前に映した頂点の識別子。前の入力の同じ添字の頂点が同じ識別子ならその像を使い、違えば前の入力から識別子で探す。前の入力に無ければ None を返す。
    pub(super) fn find映した頂点の識別子(&self, 添字: usize, 元: &頂点の識別子) -> Option<&'前 頂点の識別子> {
        let 前の頂点list = self.入力.頂点list().as_slice();
        let 前の添字 = match 前の頂点list.get(添字) {
            Some(前の頂点) if 前の頂点.識別子() == 元 => 添字,
            Some(_) | None => *self.頂点の添字map.get_or_init(|| 前の頂点list.iter().enumerate().map(|(添字, 頂点)| (頂点.識別子(), 添字)).collect()).get(元)?,
        };
        self.出力.頂点list().as_slice().get(calc出力での鏡の像の添字(前の頂点list.len(), 前の添字)).map(MEntity::識別子)
    }

    // @explain 今の入力の添字にある面(`元`)を前に映した面の識別子。探し方は頂点と同じである。
    pub(super) fn find映した面の識別子(&self, 添字: usize, 元: &面の識別子) -> Option<&'前 面の識別子> {
        let 前の面list = self.入力.面list().as_slice();
        let 前の添字 = match 前の面list.get(添字) {
            Some(前の面) if 前の面.識別子() == 元 => 添字,
            Some(_) | None => *self.面の添字map.get_or_init(|| 前の面list.iter().enumerate().map(|(添字, 面)| (面.識別子(), 添字)).collect()).get(元)?,
        };
        self.出力.面list().as_slice().get(calc出力での鏡の像の添字(前の面list.len(), 前の添字)).map(MEntity::識別子)
    }
}
