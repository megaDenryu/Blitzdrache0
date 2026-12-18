//! @explain @see 散布: チャンクごとの散布の設定を変える散布のコマンドと、設定と道路と建物から導いた個体の位置listと、書き換えた範囲から位置listを再計算するかを決める規則を持つ。
//! 乱数・ポアソンディスクの候補・除外の規則の純粋な計算は `散布の位置の計算` が持ち、このモジュールは世界のファイルへの出し入れを持つ。世界のファイルは、チャンクごとの散布の設定を `世界の散布の設定` で持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「散布の約束」。

#[path = "散布/世界の散布の設定def.rs"]
mod 世界の散布の設定def;
#[path = "散布/散布command.rs"]
mod 散布command;
#[path = "散布/散布の個体list.rs"]
mod 散布の個体list;
#[path = "散布/散布の個体の再計算kind.rs"]
mod 散布の個体の再計算kind;
#[path = "散布/散布の前の設定def.rs"]
mod 散布の前の設定def;
#[path = "散布/散布の確認error.rs"]
mod 散布の確認error;
#[path = "散布/確かめた散布のコマンドdef.rs"]
mod 確かめた散布のコマンドdef;

pub use 世界の散布の設定def::世界の散布の設定;
pub use 散布command::散布Command;
pub use 散布の個体list::散布の個体List;
pub use 散布の個体の再計算kind::散布の個体の再計算Kind;
pub use 散布の前の設定def::散布の前の設定;
pub use 散布の確認error::散布の確認Error;
pub use 確かめた散布のコマンドdef::確かめた散布のコマンド;
