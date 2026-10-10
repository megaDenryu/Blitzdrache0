//! 道路: チャンクの上に引く、制御点の列と道路の設定の組と、それを変える道路のコマンドを持つ。
//! 道路はゲームのエンジンへは変換せず、地形への作用(切土盛土・泥の焼き直し)と散布の除外にだけ効く。曲線と帯と切土盛土と泥の帯の純粋な計算は `道路の形の計算` が持つ。
//! 世界のファイルは、チャンクごとの道路の一覧と泥の被覆を `世界の道路` で持つ。道路のコマンドの選択肢は、道路の一覧を変える(泥の焼き直しを伴いうる)・切土盛土する・泥を焼き直すの3つである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「道路の約束」。

#[path = "道路/チャンクの道路の一覧def.rs"]
mod チャンクの道路の一覧def;
#[path = "道路/チャンクの道路def.rs"]
mod チャンクの道路def;
#[path = "道路/世界の道路def.rs"]
mod 世界の道路def;
#[path = "道路/泥の焼き直しの前def.rs"]
mod 泥の焼き直しの前def;
#[path = "道路/確かめた道路のコマンドdef.rs"]
mod 確かめた道路のコマンドdef;
#[path = "道路/範囲の格子点の位置def.rs"]
mod 範囲の格子点の位置def;
#[path = "道路/道路のコマンドdef.rs"]
mod 道路のコマンドdef;
#[cfg(test)]
#[path = "道路/道路のコマンドtests.rs"]
mod 道路のコマンドtests;
#[path = "道路/道路のコマンドを確かめられない理由def.rs"]
mod 道路のコマンドを確かめられない理由def;
#[path = "道路/道路の下の泥を焼き直すかdef.rs"]
mod 道路の下の泥を焼き直すかdef;
#[path = "道路/道路の取り消しの材料def.rs"]
mod 道路の取り消しの材料def;
#[path = "道路/道路の変更の前def.rs"]
mod 道路の変更の前def;
#[path = "道路/道路の変更def.rs"]
mod 道路の変更def;
#[cfg(test)]
#[path = "道路/道路の泥の焼き直しtests.rs"]
mod 道路の泥の焼き直しtests;
#[path = "道路/道路の泥の被覆def.rs"]
mod 道路の泥の被覆def;
#[path = "道路/道路の番号def.rs"]
mod 道路の番号def;
#[path = "道路/道路の設定def.rs"]
mod 道路の設定def;
#[cfg(test)]
#[path = "道路/道路test準備.rs"]
mod 道路test準備;
#[path = "道路/道路点の挿入先def.rs"]
mod 道路点の挿入先def;
#[path = "道路/道路点の番号def.rs"]
mod 道路点の番号def;

pub use チャンクの道路の一覧def::チャンクの道路List;
pub use チャンクの道路def::チャンクの道路;
pub use 世界の道路def::世界の道路;
pub use 泥の焼き直しの前def::泥の焼き直しの前;
pub use 確かめた道路のコマンドdef::確かめた道路のコマンド;
pub(crate) use 範囲の格子点の位置def::範囲の格子点の位置;
pub use 道路のコマンドdef::道路Command;
pub use 道路のコマンドを確かめられない理由def::道路のコマンドの確認Error;
pub use 道路の下の泥を焼き直すかdef::道路の下の泥を焼き直すか;
pub use 道路の取り消しの材料def::道路の取り消しの材料;
pub use 道路の変更の前def::道路の変更の前;
pub use 道路の変更def::道路の変更;
pub use 道路の泥の被覆def::{覆った格子点, 道路の泥の被覆};
pub use 道路の番号def::道路の番号;
pub use 道路の設定def::道路の設定;
pub use 道路点の挿入先def::道路点の挿入先;
pub use 道路点の番号def::道路点の番号;
