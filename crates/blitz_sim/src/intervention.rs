//! 介入(intervention。判断53): プレイヤーイベントをシミュレーションへ流し込む型付きの値。
//! 参照: `_doc/設計/シミュレーション層.md`「介入モデル」。

#[path = "intervention/encode.rs"]
mod encode;
#[path = "intervention/kind.rs"]
mod kind;
#[path = "intervention/インパルスdef.rs"]
mod インパルスdef;
#[path = "intervention/インパルスの生成errordef.rs"]
mod インパルスの生成errordef;

pub use encode::toバイト列;
pub use kind::介入;
pub use インパルスdef::インパルス;
pub use インパルスの生成errordef::インパルスの生成Error;
