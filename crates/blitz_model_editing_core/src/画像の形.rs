//! 画像の形: モデルが持つ画像の値。画像は寸法と、一辺64画素の区画の `Arc` の列で持ち、モデルの名前付きの画像Mapは画像ごとに `Arc` で持つ。PNG と JPEG の復号と、画素1つの sRGB の色と、材質と筆が使う線形の色もここに置く。
//! 区画は作った後に変えず、区画の `Arc` が同じなら中身も同じ、という約束で、履歴・表示・保存が差分を見分ける。名前付きの画像Mapと材質Mapはモデル全体の値であり、層の積み重ねの外に持つ。
//! 画像を筆で塗る一筆の計算(画像の一筆)もここに置く。一筆は区画の新しい `Arc` を作り、放したときに画像の区画を書き換えるコマンドにする。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断1・判断2・判断9・判断12・判断15・判断16。

#[path = "画像の形/仮に塗った画像def.rs"]
mod 仮に塗った画像def;
#[path = "画像の形/区画の位置def.rs"]
mod 区画の位置def;
#[path = "画像の形/名前付きの画像def.rs"]
mod 名前付きの画像def;
#[path = "画像の形/名前付きの画像mapdef.rs"]
mod 名前付きの画像mapdef;
#[path = "画像の形/塗る割合def.rs"]
mod 塗る割合def;
#[path = "画像の形/塗る割合の生成errordef.rs"]
mod 塗る割合の生成errordef;
#[path = "画像の形/成分の境目listdef.rs"]
mod 成分の境目listdef;
#[path = "画像の形/成分の線形の値listdef.rs"]
mod 成分の線形の値listdef;
#[path = "画像の形/書き換える区画mapdef.rs"]
mod 書き換える区画mapdef;
#[path = "画像の形/書き換える区画mapの生成errordef.rs"]
mod 書き換える区画mapの生成errordef;
#[path = "画像の形/画像def.rs"]
mod 画像def;
#[path = "画像の形/画像の一筆def.rs"]
mod 画像の一筆def;
#[path = "画像の形/画像の上の位置def.rs"]
mod 画像の上の位置def;
#[path = "画像の形/画像の上の位置の置き換えerrordef.rs"]
mod 画像の上の位置の置き換えerrordef;
#[path = "画像の形/画像の区画def.rs"]
mod 画像の区画def;
#[path = "画像の形/画像の区画の生成errordef.rs"]
mod 画像の区画の生成errordef;
#[path = "画像の形/画像の名前def.rs"]
mod 画像の名前def;
#[path = "画像の形/画像の名前の生成errordef.rs"]
mod 画像の名前の生成errordef;
#[path = "画像の形/画像の寸法def.rs"]
mod 画像の寸法def;
#[path = "画像の形/画像の寸法の生成errordef.rs"]
mod 画像の寸法の生成errordef;
#[path = "画像の形/画像の復号.rs"]
mod 画像の復号;
#[path = "画像の形/画像の復号errordef.rs"]
mod 画像の復号errordef;
#[path = "画像の形/画像の筆def.rs"]
mod 画像の筆def;
#[path = "画像の形/画像の識別子def.rs"]
mod 画像の識別子def;
#[path = "画像の形/画素で数えた距離の二乗def.rs"]
mod 画素で数えた距離の二乗def;
#[path = "画像の形/画素の半径def.rs"]
mod 画素の半径def;
#[path = "画像の形/画素の半径の生成errordef.rs"]
mod 画素の半径の生成errordef;
#[path = "画像の形/画素の番号def.rs"]
mod 画素の番号def;
#[path = "画像の形/画素の範囲def.rs"]
mod 画素の範囲def;
#[path = "画像の形/画素の色def.rs"]
mod 画素の色def;
#[path = "画像の形/筆の軌跡の線分def.rs"]
mod 筆の軌跡の線分def;
#[path = "画像の形/線形の色def.rs"]
mod 線形の色def;
#[path = "画像の形/線形の色の生成errordef.rs"]
mod 線形の色の生成errordef;
#[path = "画像の形/行の中の横の区間def.rs"]
mod 行の中の横の区間def;
#[path = "画像の形/行順の画素def.rs"]
mod 行順の画素def;
#[path = "画像の形/触れた区画def.rs"]
mod 触れた区画def;
#[path = "画像の形/足す軌跡def.rs"]
mod 足す軌跡def;
#[path = "画像の形/距離が縮んだ画素listdef.rs"]
mod 距離が縮んだ画素listdef;

pub use 仮に塗った画像def::仮に塗った画像;
pub use 区画の位置def::区画の位置;
pub use 名前付きの画像def::名前付きの画像;
pub use 名前付きの画像mapdef::名前付きの画像Map;
pub use 塗る割合def::塗る割合;
pub use 塗る割合の生成errordef::塗る割合の生成Error;
pub use 書き換える区画mapdef::書き換える区画Map;
pub use 書き換える区画mapの生成errordef::書き換える区画Mapの生成Error;
pub use 画像def::画像;
pub use 画像の一筆def::画像の一筆;
pub use 画像の上の位置def::画像の上の位置;
pub use 画像の上の位置の置き換えerrordef::画像の上の位置の置き換えError;
pub use 画像の区画def::画像の区画;
pub use 画像の区画の生成errordef::画像の区画の生成Error;
pub use 画像の名前def::画像の名前;
pub use 画像の名前の生成errordef::画像の名前の生成Error;
pub use 画像の寸法def::画像の寸法;
pub use 画像の寸法の生成errordef::画像の寸法の生成Error;
pub use 画像の復号errordef::画像の復号Error;
pub use 画像の筆def::画像の筆;
pub use 画像の識別子def::画像の識別子;
use 画素で数えた距離の二乗def::画素で数えた距離の二乗;
pub use 画素の半径def::画素の半径;
pub use 画素の半径の生成errordef::画素の半径の生成Error;
use 画素の番号def::画素の番号;
use 画素の範囲def::画素の範囲;
pub use 画素の色def::画素の色;
use 筆の軌跡の線分def::筆の軌跡の線分;
pub use 線形の色def::線形の色;
pub use 線形の色の生成errordef::線形の色の生成Error;
use 行の中の横の区間def::行の中の横の区間;
use 行順の画素def::行順の画素;
use 触れた区画def::触れた区画;
use 足す軌跡def::足す軌跡;
use 距離が縮んだ画素listdef::距離が縮んだ画素List;
