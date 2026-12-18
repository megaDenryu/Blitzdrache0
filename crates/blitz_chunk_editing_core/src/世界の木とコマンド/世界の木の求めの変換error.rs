//! @explain @see 世界の木の求めの変換Error: 木の一覧とインスペクターが出した木の操作の求めを、世界の木のコマンドにできない理由。世界の側の変換が、コマンドを作らずに返す。
//! 参照: `_doc/設計/世界の木の実装の設計.md` の判断5・判断8。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 世界の木の求めの変換Error {
    /// @explain プレハブだけの操作(形・コンポーネント・公開パラメータの宣言など)を求めた。世界の木には無い。
    #[error("この操作はプレハブの中でだけできる。世界の物には使えない")]
    プレハブだけの操作,
    /// @explain @contract 別のチャンクの行の下へ動かそうとした。どのチャンクの子になるかは位置で決まる。
    #[error("世界の物がどのチャンクに入るかは位置で決まるので、別のチャンクの下へは動かせない。位置を変えて動かす")]
    別のチャンクの下へは動かせない,
    #[error("世界の物はチャンクの子にだけ置ける")]
    チャンクの子にだけ置ける,
    #[error("ゲームオブジェクト{}が世界に無い", .0.番号())]
    ゲームオブジェクトが無い(ゲームオブジェクトの識別子),
}

impl M不変Data for 世界の木の求めの変換Error {}
impl MValueObject for 世界の木の求めの変換Error {}
