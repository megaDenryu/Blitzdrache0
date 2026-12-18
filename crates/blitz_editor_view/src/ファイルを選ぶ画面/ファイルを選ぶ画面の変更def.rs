//! @proof ファイルを選ぶ画面の変更: 画面の部品が通知する、利用者の操作1つ。画面が `ファイルを選ぶ画面の状態` へ当てる。

use blitz_design::{MValueObject, M不変Data};

/// @proof ファイルを選ぶ画面の変更とは、ファイルを選ぶ画面の上で利用者が行った操作のことである。行は、プロジェクトフォルダーからの相対の斜線で区切った表記で指す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ファイルを選ぶ画面の変更 {
    /// @explain 木の行を左ボタンで1回押した。
    行を押した(String),
    名前を打った(String),
    新しいフォルダーの名前を打った(String),
    新しいフォルダーを押した,
    決定ボタンを押した,
    上書きするを押した,
    やめるを押した,
}
impl M不変Data for ファイルを選ぶ画面の変更 {}
impl MValueObject for ファイルを選ぶ画面の変更 {}
