//! @purpose ゲームが規則を実装し、世界実行へ刻みの結果と描画の供給を答えるための公開の名前。

pub use crate::ゲーム画面の表示内容def::{ゲーム画面の板, ゲーム画面の板の名前, ゲーム画面の板の配置, ゲーム画面の行, ゲーム画面の表示内容};
pub use crate::世界実行def::contract::{ゲーム進行の要約, 世界の形を尋ねる口の実装Error, 刻み結果};
pub use crate::世界実行def::ゲームの報告行def::ゲームの報告行;
pub use crate::世界実行def::ゲームの規則def::{
    ゲームの周期, ゲームの描画への供給, ゲームの規則, ゲームへの刻み入力, 周期の宣言, 周期の間隔, 周期を持たないKind, 物理の前の結果, 物理の結果, 物理への要求List
};
pub use crate::世界実行def::個体の識別子::エンティティID;
pub use crate::世界実行def::刻み境界で確定したプレイヤーdef::刻み境界で確定したプレイヤー;
pub use crate::世界実行def::刻み境界で確定した動く個体def::刻み境界で確定した動く個体;
pub use crate::世界実行def::地面の高さ;
pub use crate::世界実行def::観測の記録::移動の観測の要約;
pub use crate::出したコピーの表def::{
    コピーの置き場所, コピーの置き場所の生成Error, プレハブのコピーの追加Error, 出したコピー, 出したコピーのハンドル, 出したコピーの削除Error, 出したコピーの表
};
pub use crate::声の再生の指示def::{声の再生の指示, 声を出した回};
pub use crate::時間def::固定刻みの番号;
pub use crate::見せる名前の生成error::見せる名前の生成Error;
pub use crate::見せる欄def::{見せる欄, 見せる欄の値, 見せる欄の名前, 見せる欄の指し先, 見せる欄の書き換えの可否Kind, 見せる番号, 見せる選択肢, 見せる選択肢の生成Error};
pub use crate::見せる欄への書き込みcommand::{見せる欄への書き込みCommand, 見せる欄への書き込みError};
pub use crate::見せる物def::{見せる物, 見せる物List, 見せる物Listの生成Error, 見せる物の名前, 見せる物の生成Error};
