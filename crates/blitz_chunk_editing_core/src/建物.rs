//! 建物: チャンクの上に置く、建物外形定義の1つを指す配置と、それを置く・複製する・動かす・回す・消す・足元を平坦化する・Transformと名前と基礎の半径を置き換える建物のコマンドを持つ。配置情報の種類としての読み出しは `建物の配置情報格納先` が持つ。
//! 置ける建物外形定義は実行ファイルが持つ表(家屋3件)であり、見た目のモデルと外接箱を同じ地表に置く。世界のファイルは、チャンクごとの建物の一覧を `世界の建物` で持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「建物の約束」。

#[path = "建物/チャンクの建物の一覧def.rs"]
mod チャンクの建物の一覧def;
#[path = "建物/世界の建物def.rs"]
mod 世界の建物def;
#[path = "建物/今の配置から作る建物のコマンド.rs"]
mod 今の配置から作る建物のコマンド;
#[path = "建物/基礎の平坦化def.rs"]
mod 基礎の平坦化def;
#[path = "建物/建物のコマンドdef.rs"]
mod 建物のコマンドdef;
#[path = "建物/建物のベイの数def.rs"]
mod 建物のベイの数def;
#[path = "建物/建物の位置def.rs"]
mod 建物の位置def;
#[path = "建物/建物の取り消しの材料def.rs"]
mod 建物の取り消しの材料def;
#[path = "建物/建物の固有の欄def.rs"]
mod 建物の固有の欄def;
#[path = "建物/建物の基礎の半径def.rs"]
mod 建物の基礎の半径def;
#[path = "建物/建物の外接箱def.rs"]
mod 建物の外接箱def;
#[path = "建物/建物の根の高さ.rs"]
mod 建物の根の高さ;
#[path = "建物/建物の確認error.rs"]
mod 建物の確認error;
#[path = "建物/建物の識別子def.rs"]
mod 建物の識別子def;
#[path = "建物/建物の配置def.rs"]
mod 建物の配置def;
#[path = "建物/建物の配置情報def.rs"]
mod 建物の配置情報def;
#[path = "建物/建物の配置情報格納先def.rs"]
mod 建物の配置情報格納先def;
#[path = "建物/建物外形定義def.rs"]
mod 建物外形定義def;
#[path = "建物/建物定義の識別子def.rs"]
mod 建物定義の識別子def;
#[path = "建物/確かめた建物のコマンドdef.rs"]
mod 確かめた建物のコマンドdef;
#[path = "建物/置ける建物の外形定義の表.rs"]
mod 置ける建物の外形定義の表;
#[path = "建物/配置の値を置き換える建物のコマンド.rs"]
mod 配置の値を置き換える建物のコマンド;

pub use チャンクの建物の一覧def::チャンクの建物List;
pub use 世界の建物def::世界の建物;
pub use 建物のコマンドdef::建物Command;
pub use 建物のベイの数def::建物のベイの数;
pub use 建物の位置def::建物の位置;
pub use 建物の取り消しの材料def::建物の取り消しの材料;
pub use 建物の固有の欄def::建物の固有の欄;
pub use 建物の基礎の半径def::建物の基礎の半径;
pub use 建物の外接箱def::建物の外接箱;
pub use 建物の根の高さ::calc地表に合わせた仮の配置;
pub use 建物の確認error::建物の確認Error;
pub use 建物の識別子def::建物の識別子;
pub use 建物の配置def::建物の配置;
pub use 建物の配置情報def::建物の配置情報;
pub use 建物の配置情報格納先def::建物の配置情報格納先;
pub use 建物外形定義def::建物外形定義;
pub use 建物定義の識別子def::建物定義の識別子;
pub use 確かめた建物のコマンドdef::確かめた建物のコマンド;
