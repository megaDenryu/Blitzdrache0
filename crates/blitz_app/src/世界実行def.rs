//! 世界実行: ゲーム世界を進める入口を時間意味(起動時・固定刻み・描画機会の更新・描画機会の抽出・必要時・終了時)ごとに
//! 限定してアプリへ貸し、2つのゲーム(キツネの場所巡り・歩くだけ)が共有する状態を所有する型。
//! 参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「判断12」。
//!
//! 共有される状態をこの型が持つため、ゲームの種類で振り分ける`match`は、ゲーム固有の状態(進行段階・道順・移動状態)を
//! 読む口だけに残る。ゲームの種類ごとの配線は子モジュール`game`が持ち、`アプリ`からは見えない。
//! 両側が読む値の型は`contract`が1つの面として持つ。
//!
//! 遊ばない起動でも共有される状態は在る。台帳は動く個体を1体も持たず、高さ場は持たない世界、カメラはプレイヤー用の初期値、
//! 移動の記録はまだ刻んでいない記録である。遊ばない起動が刻みも操作の確定もカメラの操作も1つも行わないことは、
//! ゲームの種類の振り分け(`ゲーム配線::ゲームを遊ぶか`)が各入口の先頭で決める。
//!
//! 入口は時間意味ごとのファイルにある。起動時は`create`、固定刻みは`tick`、描画機会の更新と抽出は`draw`、
//! 起動時と必要時の高さ場と動く個体の宣言は`height_field`、終了時の要約は`draw`と同じ抽出の面に置く。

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
#[path = "世界実行def/ゲーム状態の台帳def.rs"]
mod ゲーム状態の台帳def;
#[path = "世界実行def/世界の形のポート.rs"]
mod 世界の形のポート;
#[cfg(test)]
#[path = "世界実行def/世界の形のポートtests.rs"]
mod 世界の形のポートtests;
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
#[path = "世界実行def/高さ場.rs"]
mod 高さ場;

pub(crate) use 刻みの秒数::ゲーム更新の刻みの長さ;

use blitz_engine::高さ場::高さ場の読み口;

use カメラの配線::プレイヤーカメラの配線;
use ゲーム状態の台帳def::ゲーム状態の台帳;
use 観測の記録::移動の観測の記録;

use crate::input::ゲーム操作の適用の方式;

/// `ゲーム配線`はどのゲームを回すかの振り分けとゲーム固有の状態だけを持つ。
/// `操作の適用の方式`は実ウィンドウから届く操作をフレーム数の決まった実行で遮断する方式であり、ゲームの種類によらない。
/// `台帳`は動く個体の描画先と供給値、`高さ場の読み口`は世界の高さ、`カメラ`はプレイヤーカメラの系統と遮蔽の復帰、
/// `移動の記録`は刻みの観測の累計であり、どれも2つのゲームが同じ1つを使う。
pub(crate) struct 世界実行 {
    ゲーム配線: game::ゲーム配線,
    操作の適用の方式: ゲーム操作の適用の方式,
    台帳: ゲーム状態の台帳,
    高さ場の読み口: 高さ場の読み口,
    カメラ: プレイヤーカメラの配線,
    移動の記録: 移動の観測の記録,
}
