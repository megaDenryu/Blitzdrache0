//! ギズモ: シーンビューへ描く、選んだ物の位置を動かす・回す・大きさを変えるギズモの、取っ手と、画面の上の線と当たりと、つまんでから動かした移りの計算。
//! 取っ手は回転の型と大きさの型が決める(`回転の取っ手`・`大きさの取っ手`)。描く線と当たりは、ワールドの形を投影した1つの折れ線から作り、長さは視点からの距離によらず約100画素である。
//! つまむ・動かす・放す入力と、egui への描画は持たない。入力はエディターの道具の層(層6)のギズモの道具が受け、描画は層4が受ける。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」。

#[cfg(test)]
#[path = "ギズモ/ギズモのtest準備.rs"]
mod ギズモのtest準備;
#[path = "ギズモ/ギズモのつかみdef.rs"]
mod ギズモのつかみdef;
#[cfg(test)]
#[path = "ギズモ/ギズモのつかみtests.rs"]
mod ギズモのつかみtests;
#[path = "ギズモ/ギズモの取っ手def.rs"]
mod ギズモの取っ手def;
#[path = "ギズモ/ギズモの図形def.rs"]
mod ギズモの図形def;
#[cfg(test)]
#[path = "ギズモ/ギズモの図形tests.rs"]
mod ギズモの図形tests;
#[path = "ギズモ/ギズモの移りdef.rs"]
mod ギズモの移りdef;
#[cfg(test)]
#[path = "ギズモ/ギズモの移りtests.rs"]
mod ギズモの移りtests;
#[path = "ギズモ/ギズモの線def.rs"]
mod ギズモの線def;
#[path = "ギズモ/回転の取っ手def.rs"]
mod 回転の取っ手def;
#[path = "ギズモ/大きさの取っ手def.rs"]
mod 大きさの取っ手def;
#[path = "ギズモ/画素の折れ線def.rs"]
mod 画素の折れ線def;
#[path = "ギズモ/選んでいる配置情報のtransformのギズモ.rs"]
mod 選んでいる配置情報のtransformのギズモ;

pub use ギズモのつかみdef::ギズモのつかみ;
pub use ギズモの取っ手def::ギズモの取っ手;
pub use ギズモの図形def::ギズモの図形;
pub use ギズモの移りdef::ギズモの移り;
pub use ギズモの線def::ギズモの線;
pub use 回転の取っ手def::回転の取っ手;
pub use 大きさの取っ手def::大きさの取っ手;
pub use 画素の折れ線def::画素の折れ線;
pub use 選んでいる配置情報のtransformのギズモ::選んでいる配置情報のTransformのギズモ;
