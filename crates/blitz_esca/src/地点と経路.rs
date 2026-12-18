//! @see @explain @contract ゲーム『Esca』の第2段階「地点と経路の表現」。地点と経路のつながりと経路の開閉(Issue #187 の作業G1)と、区域と歩行との接続(作業G2)を持つ。
//!
//! つながりは、ステージを作る時点で通れる可能性のある経路を全部置いた、作った後に変わらない地図(`地点と経路のグラフ`)として持つ。
//! 地点は地面を上から見た多角形の区域を持ち、経路は種類と、両端の区域が共有する辺で指す通り口と、開閉の予定を持つ。地図は区域と通り口の不変条件を検証してから作る。
//! どの経路がいま閉じているかは、地図と別の状態(`経路の開閉の状態`)として持ち、開閉の状態遷移がその新しい値を返す。状態は地図を持つ規則(`経路の開閉の規則`)からだけ作る。
//! 開閉のきっかけは、出来事から作られる開閉の命令と、状態遷移パラメータの時刻に来た予定の2つである。閉じられるのは封鎖できる種類の経路だけである。
//! 歩行の側は、地図の区域と、どの通り口が通れるかを決める開閉の状態を空間制約(`区域の空間制約`)として受け取り、区域の境目では滑り、開いた通り口では隣の区域へ入る。
//! 参照: `_doc/設計/Esca/設計正本.md` 5節。

#[path = "地点と経路/区域の中の移動.rs"]
pub(crate) mod 区域の中の移動;
#[path = "地点と経路/区域の中の移動の型.rs"]
pub(crate) mod 区域の中の移動の型;
#[path = "地点と経路/区域の形.rs"]
pub(crate) mod 区域の形;
#[path = "地点と経路/図式.rs"]
pub(crate) mod 図式;
#[path = "地点と経路/地図.rs"]
pub(crate) mod 地図;
#[path = "地点と経路/地図の生成error.rs"]
pub(crate) mod 地図の生成error;
#[path = "地点と経路/地図の確認.rs"]
pub(crate) mod 地図の確認;
#[path = "地点と経路/封鎖できる経路.rs"]
pub(crate) mod 封鎖できる経路;
#[path = "地点と経路/指定error.rs"]
pub(crate) mod 指定error;
#[path = "地点と経路/時間帯.rs"]
pub(crate) mod 時間帯;
#[path = "地点と経路/種類.rs"]
pub(crate) mod 種類;
#[path = "地点と経路/積み荷.rs"]
pub(crate) mod 積み荷;
#[path = "地点と経路/空間制約.rs"]
pub(crate) mod 空間制約;
#[path = "地点と経路/識別子.rs"]
pub(crate) mod 識別子;
#[path = "地点と経路/通り口.rs"]
pub(crate) mod 通り口;
#[path = "地点と経路/通り口の照合.rs"]
pub(crate) mod 通り口の照合;
#[path = "地点と経路/開閉の予定.rs"]
pub(crate) mod 開閉の予定;
#[path = "地点と経路/開閉の出来事.rs"]
pub(crate) mod 開閉の出来事;
#[path = "地点と経路/開閉の命令.rs"]
pub(crate) mod 開閉の命令;
#[path = "地点と経路/開閉の状態.rs"]
pub(crate) mod 開閉の状態;
#[path = "地点と経路/開閉の状態の指定.rs"]
pub(crate) mod 開閉の状態の指定;
#[path = "地点と経路/開閉の規則.rs"]
pub(crate) mod 開閉の規則;

pub use 区域の中の移動の型::{区域の中の移動Error, 区域の中の移動Parameter, 区域の中の移動の結果};
pub use 区域の形::{区域, 区域Parameter, 区域の頂点};
pub use 図式::{地点, 地点と経路の図式};
pub use 地図::{地点と経路のグラフ, 経路の両端};
pub use 地図の生成error::地図の生成Error;
pub use 封鎖できる経路::封鎖できる経路の識別子;
pub use 指定error::経路の指定Error;
pub use 時間帯::{閉じている時間帯, 閉じている時間帯Parameter, 閉じている時間帯の生成Error};
pub use 種類::経路Kind;
pub use 積み荷::経路の積み荷;
pub use 空間制約::{区域の空間制約, 点を含む地点の検索Error};
pub use 識別子::{地点の識別子, 経路の識別子};
pub use 通り口::{区域の辺の所在, 区域の辺の番号, 確かめた通り口, 通り口の指定, 通り口の開閉の対象};
pub use 開閉の予定::{経路の開閉, 経路の開閉の予定, 経路の開閉の予定の生成Error};
pub use 開閉の出来事::経路の開閉Event;
pub use 開閉の命令::経路の開閉Command;
pub use 開閉の状態::経路の開閉の状態;
pub use 開閉の状態の指定::経路の開閉の状態Parameter;
pub use 開閉の規則::経路の開閉の規則;
