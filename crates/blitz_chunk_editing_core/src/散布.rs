//! 散布: チャンクごとの散布の設定を変える散布のコマンドと、設定と道路と建物から導いた個体の位置listと、書き換えた範囲から位置listを求め直すかを決める規則を持つ。
//! 乱数・ポアソンディスクの候補・除外の規則の純粋な計算は `散布の位置の計算` が持ち、このモジュールは世界のファイルへの出し入れを持つ。世界のファイルは、チャンクごとの散布の設定を `世界の散布の設定` で持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「散布の約束」。

#[path = "散布/世界の散布の設定def.rs"]
mod 世界の散布の設定def;
#[path = "散布/散布commanddef.rs"]
mod 散布commanddef;
#[path = "散布/散布の個体listdef.rs"]
mod 散布の個体listdef;
#[path = "散布/散布の個体の求め直し方def.rs"]
mod 散布の個体の求め直し方def;
#[path = "散布/散布の前の設定def.rs"]
mod 散布の前の設定def;
#[path = "散布/散布の確認errordef.rs"]
mod 散布の確認errordef;
#[path = "散布/確かめた散布のコマンドdef.rs"]
mod 確かめた散布のコマンドdef;

pub use 世界の散布の設定def::世界の散布の設定;
pub use 散布commanddef::散布Command;
pub use 散布の個体listdef::散布の個体List;
pub use 散布の個体の求め直し方def::散布の個体の求め直し方;
pub use 散布の前の設定def::散布の前の設定;
pub use 散布の確認errordef::散布の確認Error;
pub use 確かめた散布のコマンドdef::確かめた散布のコマンド;
