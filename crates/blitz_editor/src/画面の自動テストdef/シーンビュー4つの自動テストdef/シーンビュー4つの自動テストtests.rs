//! シーンビュー4つの自動テストの試験を、不変条件ごとに接続する。

#[cfg(test)]
#[path = "シーンビュー4つの自動テストtests/手順の結果tests.rs"]
mod 手順の結果tests;
#[cfg(test)]
#[path = "シーンビュー4つの自動テストtests/手順の進行tests.rs"]
mod 手順の進行tests;
#[cfg(test)]
#[path = "シーンビュー4つの自動テストtests/手順の進行test準備.rs"]
mod 手順の進行test準備;
#[cfg(test)]
#[path = "シーンビュー4つの自動テストtests/覚えた標本を捨てるtests.rs"]
mod 覚えた標本を捨てるtests;
