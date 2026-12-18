//! @see @contract @explain 飾りの入力。枠・部品・群の輪郭を作るために、使い手(エディターの画面の層)が渡す値の型を持つ。
//!
//! 座標は egui の点(モックの CSS の px と同じ大きさ)の画面の座標であり、返す輪郭の点も画面の座標である。
//! 入力は等しさを比べられる値であり、同じ入力から作った図形を取っておく側が、入力の等しさで作り直すかを決める。
//! 参照: `_doc/設計/ミュシャ風の装飾/任務Aの設計.md` の判断7。

#[path = "飾りの入力/タブの入力def.rs"]
mod タブの入力def;
#[path = "飾りの入力/枠の入力def.rs"]
mod 枠の入力def;
#[path = "飾りの入力/群kind.rs"]
mod 群kind;
#[path = "飾りの入力/群の入力def.rs"]
mod 群の入力def;
#[path = "飾りの入力/群の項目def.rs"]
mod 群の項目def;
#[path = "飾りの入力/部品kind.rs"]
mod 部品kind;
#[path = "飾りの入力/部品の入力def.rs"]
mod 部品の入力def;
#[path = "飾りの入力/部品の状態def.rs"]
mod 部品の状態def;

pub use タブの入力def::タブの入力;
pub use 枠の入力def::枠の入力;
pub use 群kind::群Kind;
pub use 群の入力def::群の入力;
pub use 群の項目def::群の項目;
pub use 部品kind::部品Kind;
pub use 部品の入力def::部品の入力;
pub use 部品の状態def::部品の状態;
