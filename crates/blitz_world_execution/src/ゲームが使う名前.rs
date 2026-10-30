//! ゲームが規則を実装し、世界実行へ刻みの結果と描画の供給を答えるための公開の名前。

pub use crate::ゲーム画面の表示内容def::ゲーム画面の表示内容;
pub use crate::世界実行def::contract::{ゲーム進行の要約, 世界の形を尋ねる口の実装Error, 刻み結果};
pub use crate::世界実行def::ゲームの規則def::{
    ゲームの周期, ゲームの描画への供給, ゲームの規則, ゲームへの刻み入力, 周期の宣言, 周期の間隔, 周期を持たないKind, 物理の前の結果, 物理の結果, 物理への要求List
};
pub use crate::世界実行def::個体の識別子::エンティティID;
pub use crate::世界実行def::刻み境界で確定したプレイヤーdef::刻み境界で確定したプレイヤー;
pub use crate::世界実行def::地面の高さ;
pub use crate::世界実行def::観測の記録::移動の観測の要約;
pub use crate::時間def::固定刻みの番号;
