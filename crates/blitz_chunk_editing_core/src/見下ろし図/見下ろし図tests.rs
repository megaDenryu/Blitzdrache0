//! 見下ろし図の4つの計算が、ブラウザ版(`editor_web/src/ツール/チャンク編集/編集モデル/`)と同じ入力で同じ結果を返すことを確かめる。
//! 期待の値は、ブラウザ版の関数を node 22 で同じ入力に呼んで求めた値である。
//! あわせて、見下ろし図のコマンドの適用・取り消し・揃いと、下書きの区画の保存と読み直しを確かめる。

#[path = "見下ろし図tests/コマンドtest準備.rs"]
mod コマンドtest準備;
#[path = "見下ろし図tests/下書きの保存と塗りtests.rs"]
mod 下書きの保存と塗りtests;
#[path = "見下ろし図tests/等高線から生成するtests.rs"]
mod 等高線から生成するtests;
#[path = "見下ろし図tests/等高線を導くtests.rs"]
mod 等高線を導くtests;
#[path = "見下ろし図tests/粗マスtests.rs"]
mod 粗マスtests;
#[path = "見下ろし図tests/見下ろし図のコマンドtests.rs"]
mod 見下ろし図のコマンドtests;
#[path = "見下ろし図tests/試験の格子.rs"]
mod 試験の格子;
