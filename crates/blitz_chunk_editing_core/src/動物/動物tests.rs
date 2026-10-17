//! 動物の試験。区画の保存と読み戻し・壊れた区画の拒否と、動物のコマンドの適用と取り消し・拒否・変更の範囲と操作の名前を、ファイルを分けて確かめる。

#[path = "動物tests/動物のコマンドtests.rs"]
mod 動物のコマンドtests;
#[path = "動物tests/動物のコマンドの変更の範囲tests.rs"]
mod 動物のコマンドの変更の範囲tests;
#[path = "動物tests/動物のコマンドの拒否tests.rs"]
mod 動物のコマンドの拒否tests;
#[path = "動物tests/動物の区画のバイト列test準備.rs"]
mod 動物の区画のバイト列test準備;
#[path = "動物tests/動物の区画の保存tests.rs"]
mod 動物の区画の保存tests;
