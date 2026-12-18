//! @explain @coupled 鏡の出力の並び順: 鏡像の層の出力で、頂点と面を、入力の要素の列に、それを映した像の列を続けて並べる規則。
//! 並べ方(`iter出力順に並べた鏡の元と像`・`calc出力での鏡の像の添字`)は、出力を作る `apply` と、要素を使い回して位置と属性を計算し直す `apply要素を使い回す操作` と、前の出力から像を探す `前の鏡の像` の3つが使う。要素の引き継ぎの規則(`鏡の元と像Kind::calc元の要素を写す引き継ぎ`)は、`apply` と `apply要素を使い回す操作` の2つが使う。並べ方か引き継ぎを変えるときは、このファイルだけを変える。

use crate::要素の引き継ぎ;

// @proof 鏡の元と像Kindとは、鏡の出力の要素が、入力の要素そのもの(元)か、それを鏡で映した像かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 鏡の元と像Kind {
    元, // 入力の要素そのもの
    像, // 入力の要素を鏡で映した要素
}

impl 鏡の元と像Kind {
    // @explain @coupled 鏡の出力の要素1つの引き継ぎ。元の要素も、それを映した像も、入力の要素の属性の値を写す。出力の属性は、元と像ごとのこの規則だけで決まる。この規則を変えるときは、網羅的な match にしておくことで、コンパイラがすべての呼び出し箇所を検出できるようにする。
    pub(super) fn calc元の要素を写す引き継ぎ<番号>(self, 元の番号: 番号) -> 要素の引き継ぎ<番号> {
        match self {
            Self::元 | Self::像 => 要素の引き継ぎ::写す(元の番号),
        }
    }
}

// @explain @contract 入力の要素ごとの元と像を、出力の並び順に並べる。元の列のあとに、像の列を続ける。前提: 像の列は、元の列と同じ数を同じ順に持つ。
pub(super) fn iter出力順に並べた鏡の元と像<要素>(元list: impl IntoIterator<Item = 要素>, 像list: impl IntoIterator<Item = 要素>) -> impl Iterator<Item = (鏡の元と像Kind, 要素)> {
    元list.into_iter().map(|要素| (鏡の元と像Kind::元, 要素)).chain(像list.into_iter().map(|要素| (鏡の元と像Kind::像, 要素)))
}

// @explain 入力の添字の要素を映した像の、出力の中の添字。像の列は元の列(入力の要素の数)のあとに続く。
pub(super) fn calc出力での鏡の像の添字(入力の要素の数: usize, 元の添字: usize) -> usize {
    入力の要素の数 + 元の添字
}
