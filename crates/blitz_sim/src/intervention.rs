//! @explain @see 介入(intervention。判断53): プレイヤーイベントをシミュレーションへ流し込む型付きの値。
//! 参照: `_doc/設計/シミュレーション層.md`「介入モデル」。

#[path = "intervention/encode.rs"]
mod encode;
#[path = "intervention/kind.rs"]
mod kind;

pub use encode::toバイト列;
pub use kind::介入;
