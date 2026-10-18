//! 派生表現の公開の振る舞いのテストを所有するモジュール。担うのは、解像度の値域と、方向性の強い環境の明るさの違いを束ねることだけである。
//!
//! 数学の法則・往復・決定性・契約の回帰テストは`テストツール`にある。GPUと突き合わせる検査は
//! `cargo xtask derived-environment`が別に持つ。

#![allow(clippy::unwrap_used)]

#[path = "派生表現tests/方向性の強い環境tests.rs"]
mod 方向性の強い環境tests;
#[path = "派生表現tests/解像度tests.rs"]
mod 解像度tests;
