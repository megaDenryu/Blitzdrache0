//! @explain キーフレームの補間Kind: 人がキーフレームに付ける、次のキーフレームまでの回転の求め方。保存の形に入る。
//! 書き出しの形の区間の式の種類(`blitz_math` の `区間の式Kind`)とは別の型である。取っ手で接線を人が決める選択肢を足しても、式の種類とゲームの評価を変えずに済ませるためである。写し方は書き出しの形が持つ。
//! 参照: `_doc/設計/アニメーションの実装の設計.md` の判断4、`_doc/設計/アニメーションクリップのコアの実装の設計.md` の判断B6。

use blitz_design::{MValueObject, M不変Data};

/// @explain キーフレームの補間Kindとは、キーフレームから次のキーフレームまでの回転の求め方(一定・線形・滑らか)のことである。既定(`Default`)は滑らかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum キーフレームの補間Kind {
    /// @explain 次のキーフレームまで、このキーフレームの回転のままにする。
    一定,
    /// @explain 球面線形補間で回す。
    線形,
    /// @explain 前後のキーフレームから自動の接線を求め、山か谷の成分の接線を0にして、成分ごとの3次のエルミート補間で回す。
    #[default]
    滑らか,
}

impl M不変Data for キーフレームの補間Kind {}
impl MValueObject for キーフレームの補間Kind {}
