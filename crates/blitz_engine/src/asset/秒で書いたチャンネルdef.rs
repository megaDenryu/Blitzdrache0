//! @explain @external @see 秒で書いたチャンネル: 時刻を単精度の秒で持つキーの列と、glTF のサンプラーの補間の組。glTF のアニメーションと、古い版のシーンの実行時形式が、この形でアニメーションを持つ。
//! この形から実行用のアニメーションクリップを作る規則は `秒で書いたキーの列の変換.rs` の1か所にある。
//! 参照: `_doc/設計/実行用のアニメーションクリップと評価の実装の設計.md` の判断E4。

use blitz_math::秒;

use super::チャンネルの値def::チャンネルの値;

/// @external @explain 秒で書いたキーの補間とは、glTF のサンプラーの補間(STEP・LINEAR・CUBICSPLINE)のことである。CUBICSPLINE は、キーごとの入りと出の毎秒の接線を持つ。
#[derive(Debug, Clone, PartialEq)]
pub enum 秒で書いたキーの補間<接線> {
    /// @external @explain glTF の STEP。次のキーの時刻まで始まりの値を保つ。
    ステップ,
    /// @external @explain glTF の LINEAR。
    線形,
    /// @external @contract glTF の CUBICSPLINE。2つの列は、キーごとの入りと出の毎秒の接線であり、キーの数と同じ長さを持つ。
    三次スプライン { 入りの接線list: Vec<接線>, 出の接線list: Vec<接線> },
}

/// @explain @contract 秒で書いたチャンネルとは、1つのジョイントの1つの成分の、秒の時刻の列と値の列と補間の組のことである。列の長さと時刻の順序は、実行用のアニメーションクリップへ変換する関数が検査する。
#[derive(Debug, Clone, PartialEq)]
pub struct 秒で書いたチャンネル<値: チャンネルの値> {
    時刻list: Vec<秒>,
    値list: Vec<値>,
    補間: 秒で書いたキーの補間<値::接線>,
}

impl<値: チャンネルの値> 秒で書いたチャンネル<値> {
    pub fn from時刻listと値listと補間(時刻list: Vec<秒>, 値list: Vec<値>, 補間: 秒で書いたキーの補間<値::接線>) -> Self {
        Self { 時刻list, 値list, 補間 }
    }

    // @explain @coupled 時刻の列・値の列・補間を渡し、使い切る。アニメーションクリップへ変換する関数が読む。
    pub(crate) fn into時刻listと値listと補間(self) -> (Vec<秒>, Vec<値>, 秒で書いたキーの補間<値::接線>) {
        (self.時刻list, self.値list, self.補間)
    }
}
