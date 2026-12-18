//! @purpose @contract ベイク済み画像のテクセル座標と物理条件の間の写像を所有するモジュール。担当するのは、各ベイク済み画像の解像度・テクセルの添字と単位位置の
//! 行き来・条件(半径と余弦の組)と単位位置の行き来である。
//!
//! 焼く側と参照する側が同じ写像を通ることをこのモジュール1つが保証する。写像を積分の中へ散らすと、焼いた座標と参照する座標が
//! 食い違って気付かないうちに色がずれるという、絵にしか現れない欠陥になる。往復が恒等であることは`テストツール`の回帰テストが検査する。

pub(in crate::atmosphere) mod skyview_lookup;
pub(in crate::atmosphere) mod skyview_mapping;
#[path = "mapping/テクセルの単位位置.rs"]
pub(in crate::atmosphere) mod テクセルの単位位置;
#[path = "mapping/多重散乱のベイク済み画像の写像.rs"]
pub(in crate::atmosphere) mod 多重散乱のベイク済み画像の写像;
#[path = "mapping/大気のベイク済み画像の解像度.rs"]
pub(in crate::atmosphere) mod 大気のベイク済み画像の解像度;
#[path = "mapping/太陽相対フレーム.rs"]
pub(in crate::atmosphere) mod 太陽相対フレーム;
#[path = "mapping/空中遠近ボリュームの写像.rs"]
pub(in crate::atmosphere) mod 空中遠近ボリュームの写像;
#[path = "mapping/透過率のベイク済み画像の写像.rs"]
pub(in crate::atmosphere) mod 透過率のベイク済み画像の写像;
#[path = "mapping/遠方環境の解像度.rs"]
pub(in crate::atmosphere) mod 遠方環境の解像度;
