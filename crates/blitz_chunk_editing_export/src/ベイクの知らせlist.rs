//! @contract プレハブの書き出しの結果からベイクの知らせへ変えるのは、この型の1か所だけである。プロジェクトのプレハブとチャンクの中身は、ここで作った知らせに、それぞれの名指し(プレハブの表記・チャンク座標)を組にする。

use blitz_prefab_editing_export::実行用のプレハブの書き出し結果;

use crate::ベイクの知らせ;

/// @proof ベイクの知らせListとは、1つのプレハブの書き出しの結果が持つベイクの知らせを、適用しなかった値(出現の木の先行順)、除いた重みが1組以上ある形(形の鍵の順)の順に並べたもののことである。
pub(crate) struct ベイクの知らせList(Vec<ベイクの知らせ>);

impl ベイクの知らせList {
    pub(crate) fn from書き出し結果(結果: &実行用のプレハブの書き出し結果) -> Self {
        let 値の知らせ = 結果.適用しなかった値list().iter().cloned().map(|(経路, 値)| ベイクの知らせ::値を適用しなかった { 経路, 値 });
        let 重みの知らせ = 結果
            .どこにも無い骨を指す重みの数list()
            .iter()
            .copied()
            .filter(|重み| 重み.組の数() > 0)
            .map(|重み| ベイクの知らせ::どこにも無い骨を指す重みを除いた { 重み });
        Self(値の知らせ.chain(重みの知らせ).collect())
    }
}

impl IntoIterator for ベイクの知らせList {
    type Item = ベイクの知らせ;
    type IntoIter = std::vec::IntoIter<ベイクの知らせ>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
