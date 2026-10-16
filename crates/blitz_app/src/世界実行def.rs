//! 世界実行: ゲーム世界を進める入口を時間意味(起動時・固定刻み・描画機会の更新・描画機会の抽出・必要時・終了時)ごとに
//! 限定してアプリへ貸し、2つのゲーム(キツネの場所巡り・歩くだけ)が共有する状態を所有する型。
//! 参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「判断12」。
//!
//! 回すゲームは型の引数`G`であり、トレイト`ゲームの規則`(`ゲームの規則def`)を実装する。世界実行が決める順序は、1刻みの
//! 「周期 → 物理の前 → 物理 → 物理の後 → 刻みの確定」と、描画機会ごとの描画への供給だけである。共有される状態をこの型が持ち、
//! ゲームはゲーム固有の状態だけを持つ。ゲームの種類ごとの型は子モジュール`game`が持つ。
//! 両側が読む値の型は`contract`が1つの面として持つ。`アプリ`が名前で使えるのは、再公開したトレイトとゲームの型と`contract`の値の型だけである。
//!
//! 遊ばない起動でも共有される状態は在る。台帳は動く個体を1体も持たず、高さ場は持たない世界、カメラはプレイヤー用の初期値、
//! 移動の記録はまだ刻んでいない記録である。遊ばない起動が刻みも操作の確定もカメラの操作も高さ場の読み込みも1つも行わないことは、
//! `ゲームの規則::ゲームを遊ぶか`が各入口の先頭で決める。
//!
//! 入口は時間意味ごとのファイルにある。起動時は`create`、固定刻みは`固定刻みの入口`、描画機会の更新と抽出は`draw`、
//! 起動時と必要時の高さ場と動く個体の宣言は`高さ場`、終了時の要約は`draw`と同じ抽出の面に置く。

#[path = "世界実行def/camera_system.rs"]
mod camera_system;
#[path = "世界実行def/contract.rs"]
pub(crate) mod contract;
#[path = "世界実行def/create.rs"]
mod create;
#[path = "世界実行def/draw.rs"]
mod draw;
#[path = "世界実行def/game.rs"]
mod game;
#[path = "世界実行def/instrument.rs"]
mod instrument;
#[path = "世界実行def/shape_version_record.rs"]
mod shape_version_record;
#[path = "世界実行def/summary.rs"]
mod summary;
#[path = "世界実行def/カメラの配線.rs"]
mod カメラの配線;
#[cfg(test)]
#[path = "世界実行def/カメラの配線tests.rs"]
mod カメラの配線tests;
#[cfg(test)]
#[path = "世界実行def/カメラの配線のポートtest準備.rs"]
mod カメラの配線のポートtest準備;
#[path = "世界実行def/ゲームの規則def.rs"]
mod ゲームの規則def;
#[path = "世界実行def/ゲーム状態の台帳def.rs"]
mod ゲーム状態の台帳def;
#[path = "世界実行def/世界の形のポート.rs"]
mod 世界の形のポート;
#[cfg(test)]
#[path = "世界実行def/世界の形のポートtests.rs"]
mod 世界の形のポートtests;
#[path = "世界実行def/世界実行の入口def.rs"]
mod 世界実行の入口def;
#[path = "世界実行def/世界実行の入口の実装.rs"]
mod 世界実行の入口の実装;
#[path = "世界実行def/個体の識別子.rs"]
mod 個体の識別子;
#[path = "世界実行def/刻みの所要時間の分布def.rs"]
mod 刻みの所要時間の分布def;
#[cfg(test)]
#[path = "世界実行def/刻みの所要時間の分布tests.rs"]
mod 刻みの所要時間の分布tests;
#[cfg(test)]
#[path = "世界実行def/刻みの確定tests.rs"]
mod 刻みの確定tests;
#[path = "世界実行def/刻みの秒数.rs"]
mod 刻みの秒数;
#[cfg(test)]
#[path = "世界実行def/刻み入力tests.rs"]
mod 刻み入力tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "世界実行def/刻み結果tests.rs"]
mod 刻み結果tests;
#[path = "世界実行def/問い合わせ件数の分布def.rs"]
mod 問い合わせ件数の分布def;
#[path = "世界実行def/問い合わせ件数別の刻みの所要時間.rs"]
mod 問い合わせ件数別の刻みの所要時間;
#[path = "世界実行def/固定刻みの入口.rs"]
mod 固定刻みの入口;
#[path = "世界実行def/固定刻みの処理位置def.rs"]
mod 固定刻みの処理位置def;
#[cfg(test)]
#[path = "世界実行def/固定刻みの処理位置tests.rs"]
mod 固定刻みの処理位置tests;
#[cfg(test)]
#[path = "世界実行def/固定刻みの順序tests.rs"]
mod 固定刻みの順序tests;
#[cfg(test)]
#[path = "世界実行def/固定刻みの順序test準備.rs"]
mod 固定刻みの順序test準備;
#[path = "世界実行def/地面の高さ.rs"]
mod 地面の高さ;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "世界実行def/振る舞いの写し取りtests.rs"]
mod 振る舞いの写し取りtests;
#[path = "世界実行def/観測の記録.rs"]
mod 観測の記録;
#[cfg(test)]
#[path = "世界実行def/遊ばない起動tests.rs"]
mod 遊ばない起動tests;
#[cfg(test)]
#[path = "世界実行def/遊ばない起動test準備.rs"]
mod 遊ばない起動test準備;
#[path = "世界実行def/遊ばない起動の世界実行def.rs"]
mod 遊ばない起動の世界実行def;
#[path = "世界実行def/高さ場.rs"]
mod 高さ場;

pub(crate) use game::ゲーム配線;
pub(crate) use ゲームの規則def::ゲームの規則;
pub(crate) use 世界実行の入口def::世界実行の入口;
pub(crate) use 刻みの秒数::ゲーム更新の刻みの長さ;
pub(crate) use 遊ばない起動の世界実行def::遊ばない起動の世界実行;

use blitz_engine::高さ場::高さ場の読み口;

use カメラの配線::プレイヤーカメラの配線;
use ゲームの規則def::{固定刻みの物理, 物理への要求List};
use ゲーム状態の台帳def::ゲーム状態の台帳;
use 観測の記録::移動の観測の記録;

use crate::input::ゲーム操作の適用の方式;

/// `ゲーム`は回すゲームであり、ゲーム固有の状態と1つの処理の中の順序だけを持つ。
/// `操作の適用の方式`は実ウィンドウから届く操作をフレーム数の決まった実行で遮断する方式であり、ゲームの種類によらない。
/// `台帳`は動く個体の描画先と供給値、`高さ場の読み口`は世界の高さ、`カメラ`はプレイヤーカメラの系統と遮蔽の復帰、
/// `移動の記録`は刻みの観測の累計、`物理への要求`は物理の前の処理が刻みごとに書く器、`物理`は物理の処理であり、どれもゲームの種類によらない。
/// 型の引数の既定値`ゲーム配線`は、ゲームごとの型へ移す途中だけ置き、既存の呼び出しを型の引数なしのまま保つ。
pub(crate) struct 世界実行<G: ゲームの規則 = ゲーム配線> {
    ゲーム: G,
    操作の適用の方式: ゲーム操作の適用の方式,
    台帳: ゲーム状態の台帳,
    高さ場の読み口: 高さ場の読み口,
    カメラ: プレイヤーカメラの配線,
    移動の記録: 移動の観測の記録,
    物理への要求: 物理への要求List,
    物理: 固定刻みの物理,
}
