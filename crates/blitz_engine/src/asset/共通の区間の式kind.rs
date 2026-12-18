//! @explain @purpose @external @see 共通の区間の式Kind: 平行移動・回転・スケールの区間の式の種類に共通する3つの選択肢(一定・線形・エルミート)。
//! 値の型ごとの式の種類は型が違う(回転だけが球面線形を持つ)が、glTF のサンプラーの補間と保存の形の判別値は、この3つで値の型によらず1つに書ける。値の型ごとの種類との対応は、トレイト `チャンネルの値` の実装が網羅の `match` で持つ。
//! 参照: `_doc/設計/実行用のアニメーションクリップと評価の実装の設計.md` の判断E4・判断E5。

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 共通の区間の式Kind {
    /// @external 区間の中で始まりの値を保つ式(glTF の STEP)。
    一定,
    /// @external 区間の中で両端を直線(回転では大円)でつなぐ式(glTF の LINEAR)。
    線形,
    /// @external 両端の値と毎秒の接線から成分ごとの3次エルミート補間で求める式(glTF の CUBICSPLINE)。
    エルミート,
}
