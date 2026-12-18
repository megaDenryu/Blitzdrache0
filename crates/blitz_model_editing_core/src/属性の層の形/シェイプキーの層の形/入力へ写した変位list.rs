//! @explain @purpose @coupled 入力へ写した変位List: シェイプキーの変位を層へ入るメッシュの全頂点順に写した列と、その列の指定した頂点へ動かす量を足して確認する共通処理。
//! 頂点を動かすコマンドの確認(`try_calc頂点を動かした控え`)と、ドラッグ中の毎フレームの仮計算(`シェイプキーの頂点を動かす事前計算::calc頂点を仮に動かした層の結果`)は、どちらもこのメソッドで動かした変位の列を作り、変わらないか・有限でないかを同じ規則で判定する。
//! 確認するのは動かした頂点の変位だけである。動かさない頂点の変位は控えから写したものであり、控えを作るときに有限であることを確認している。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変位};

use crate::頂点の番号;

/// @explain @contract 入力へ写した変位Listとは、1つのシェイプキーの変位を、層へ入るメッシュの全頂点順に写した列のことである。保存した強さは掛けない。控えが空なら全部零である。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 入力へ写した変位List(Vec<変位<ローカル>>);

impl M不変Data for 入力へ写した変位List {}
impl MValueObject for 入力へ写した変位List {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 頂点を動かした後の変位Listの計算Error {
    変わらない, // 動かした頂点の変位が全部今と同じ
    有限でない, // 動かした頂点の変位に有限でない成分がある
}

impl M不変Data for 頂点を動かした後の変位Listの計算Error {}
impl MValueObject for 頂点を動かした後の変位Listの計算Error {}

impl 入力へ写した変位List {
    /// @explain 層へ入るメッシュの全頂点順に並べた変位の列から作る。
    pub(super) fn from変位list(変位list: Vec<変位<ローカル>>) -> Self {
        Self(変位list)
    }

    /// @explain 頂点の数だけ零の変位を並べた列。控えが空のシェイプキーの変位であり、ドラッグの対象のシェイプキーに控えが無いときの今の変位である。
    pub(super) fn zero(頂点の数: usize) -> Self {
        Self(vec![変位::零(); 頂点の数])
    }

    /// @explain @contract @coupled 頂点の番号ごとに、その頂点の変位へ動かす量を足した、全頂点分の変位の列。列の確保はこの1回だけである。動かした頂点の変位が全部今と同じなら `変わらない`、どれかが有限でなければ `有限でない` のエラーを返す。前提: 頂点の番号は入力の頂点の番号で、重複しない(呼び手の編集先と頂点の変位Listが確認する)。
    pub(crate) fn try_calc頂点を動かした後の変位list(&self, 動かす量list: impl Iterator<Item = (頂点の番号, 変位<ローカル>)>) -> Result<Vec<変位<ローカル>>, 頂点を動かした後の変位Listの計算Error> {
        let mut 動かした変位list = self.0.clone();
        let mut 変わったか = false;
        for (番号, 動かす量) in 動かす量list {
            let 動かした変位 = self.0[番号.添字()] + 動かす量;
            if !動かした変位.有限か() {
                return Err(頂点を動かした後の変位Listの計算Error::有限でない);
            }
            変わったか |= 動かした変位 != self.0[番号.添字()];
            動かした変位list[番号.添字()] = 動かした変位;
        }
        if 変わったか {
            Ok(動かした変位list)
        } else {
            Err(頂点を動かした後の変位Listの計算Error::変わらない)
        }
    }

    /// @explain 全頂点順の変位の列。
    pub(super) fn 変位list(&self) -> &[変位<ローカル>] {
        &self.0
    }
}
