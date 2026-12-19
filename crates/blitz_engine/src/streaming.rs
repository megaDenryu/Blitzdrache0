//! @explain 大域位置からストリーミング対象を決定するデバイス非依存のチャンク格子。

mod coordinator;
mod coordinator_error;
mod coordinator_progress;
mod coordinator_settings;
mod error;
mod loader;
#[path = "streaming/ストリーミングメモリ量def.rs"]
mod ストリーミングメモリ量def;
#[path = "streaming/ストリーミング予算def.rs"]
mod ストリーミング予算def;
#[path = "streaming/ストリーミング予算結果def.rs"]
mod ストリーミング予算結果def;
#[path = "streaming/ストリーミング転送量def.rs"]
mod ストリーミング転送量def;
#[path = "streaming/チャンクの中身のread_error.rs"]
mod チャンクの中身のread_error;
#[path = "streaming/チャンクの中身のファイルdef.rs"]
mod チャンクの中身のファイルdef;
#[path = "streaming/チャンク一辺def.rs"]
mod チャンク一辺def;
#[path = "streaming/チャンク一辺の表示.rs"]
mod チャンク一辺の表示;
#[path = "streaming/チャンク予算候補def.rs"]
mod チャンク予算候補def;
#[path = "streaming/チャンク台帳def.rs"]
mod チャンク台帳def;
#[path = "streaming/チャンク台帳の更新error.rs"]
mod チャンク台帳の更新error;
#[path = "streaming/チャンク格子def.rs"]
mod チャンク格子def;
#[path = "streaming/チャンク状態def.rs"]
mod チャンク状態def;
#[path = "streaming/チャンク目録def.rs"]
mod チャンク目録def;
#[path = "streaming/チャンク目録の差し替えerror.rs"]
mod チャンク目録の差し替えerror;
#[path = "streaming/チャンク目録の登録error.rs"]
mod チャンク目録の登録error;
#[path = "streaming/チャンク目録の項目def.rs"]
mod チャンク目録の項目def;
#[path = "streaming/チャンク要求def.rs"]
mod チャンク要求def;
#[path = "streaming/チャンク読込設定def.rs"]
mod チャンク読込設定def;
#[path = "streaming/チャンク集合差分def.rs"]
mod チャンク集合差分def;
#[path = "streaming/メモリの見積.rs"]
mod メモリの見積;
#[path = "streaming/リセット世代def.rs"]
mod リセット世代def;
#[path = "streaming/中身を読めなかったチャンクdef.rs"]
mod 中身を読めなかったチャンクdef;
#[path = "streaming/固定経路def.rs"]
mod 固定経路def;
#[path = "streaming/固定経路の生成error.rs"]
mod 固定経路の生成error;
#[path = "streaming/実行時チャンク目録のread_error.rs"]
mod 実行時チャンク目録のread_error;
#[path = "streaming/実行時チャンク目録のファイルdef.rs"]
mod 実行時チャンク目録のファイルdef;
#[path = "streaming/観測済み読込量def.rs"]
mod 観測済み読込量def;
#[path = "streaming/退避優位計数def.rs"]
mod 退避優位計数def;
#[path = "streaming/退避結果def.rs"]
mod 退避結果def;

pub use coordinator::{GPU転送するチャンクの地形と中身, ストリーミング調停, 読込済みチャンクの形の読み取り};
pub use coordinator_error::ストリーミング調停Error;
pub use coordinator_progress::ストリーミング進行;
pub use coordinator_settings::ストリーミング調停設定;
pub use error::チャンク格子の計算Error;
pub use loader::{チャンクのreadError, チャンクの中身の読込Result, チャンク読込器, チャンク読込完了, チャンク読込成果};
pub use ストリーミングメモリ量def::ストリーミングメモリ量;
pub use ストリーミング予算def::{ストリーミング予算, ストリーミング予算の確認Error};
pub use ストリーミング予算結果def::{ストリーミング予算結果, 予算判定};
pub use ストリーミング転送量def::ストリーミング転送量;
pub use チャンクの中身のread_error::チャンクの中身のreadError;
pub use チャンク一辺def::{チャンク一辺, チャンク一辺の生成Error};
pub use チャンク予算候補def::チャンク予算候補;
pub use チャンク台帳def::チャンク台帳;
pub use チャンク台帳の更新error::チャンク台帳の更新Error;
pub use チャンク格子def::チャンク格子;
pub use チャンク状態def::チャンク状態;
pub use チャンク目録def::チャンク目録;
pub use チャンク目録の差し替えerror::チャンク目録の差し替えError;
pub use チャンク目録の登録error::チャンク目録の登録Error;
pub use チャンク目録の項目def::チャンク目録の項目;
pub use チャンク要求def::チャンク要求;
pub use チャンク読込設定def::{チャンク読込設定, チャンク読込設定の生成Error};
pub use チャンク集合差分def::{GPU転送完了結果, チャンク集合差分, 準備完了結果, 解除報告結果};
pub use メモリの見積::{try_calcチャンクメモリ量の見積, ストリーミング見積の計算Error};
pub use リセット世代def::リセット世代;
pub use 中身を読めなかったチャンクdef::中身を読めなかったチャンク;
pub use 固定経路def::固定経路;
pub use 固定経路の生成error::固定経路の生成Error;
pub use 実行時チャンク目録のread_error::実行時チャンク目録のreadError;
pub use 実行時チャンク目録のファイルdef::実行時チャンク目録のファイル;
pub use 観測済み読込量def::観測済み読込量;
pub use 退避結果def::退避結果;
