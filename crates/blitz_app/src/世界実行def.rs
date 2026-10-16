//! 世界実行: ゲーム世界を進める入口を時間意味(起動時・固定刻み・描画機会の更新・描画機会の抽出・必要時・終了時)ごとに
//! 限定してアプリへ貸し、2つのゲーム(キツネの場所巡り・歩くだけ)が共有する状態を所有する型。
//! 参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「判断12」。
//!
//! 回すゲームは型の引数`G`であり、トレイト`ゲームの規則`(`ゲームの規則def`)を実装する。世界実行が決める順序は、1刻みの
//! 「周期 → 物理の前 → 物理 → 物理の後 → 刻みの確定」と、描画機会ごとの描画への供給だけである。共有される状態をこの型が持ち、
//! ゲームはゲーム固有の状態だけを持つ。ゲームの種類ごとの型は子モジュール`game`が持つ。
//! `アプリ`は世界実行を`Box<dyn 世界実行の入口>`で持ち、`アプリ`の本番のコードは具体のゲームの型・`ゲームの規則`・`世界実行<G>`を名前で使わず、
//! 再公開した`世界実行の入口`と`contract`の値の型だけを名前で使う。ゲームの型と`遊ばない起動の世界実行`を名前で組み立てる本番のコードは、コンポジションルートだけである。
//! 試験も組み立てのためにこれらの名前を使う。再公開は`pub(crate)`であり、可視性は同じクレートのどこからの名前の使用も止めない。
//! 両側が読む値の型は`contract`が1つの面として持つ。
//!
//! ゲームを遊ばない起動(`--game`の指定が無い起動)は、`世界実行<G>`の1種類でなく、`世界実行の入口`を別に実装する`遊ばない起動の世界実行`である。
//!
//! 入口の本文は`世界実行の入口の実装`にあるトレイトの実装が正本であり、同じ名前の固有のメソッドを持たない。組み立ては`create`にある。
//!
//! このファイルは100行を超え、行数の超過を許す台帳の宣言的データリテラルの区分に載る。超える分は子のモジュールの`#[path]`付きの宣言の並びである。
//! `世界実行`の定義をここに置くのは、子のモジュールが私有のフィールドを読むためであり、子のモジュールへ移すとフィールドを`pub(super)`へ開くことになる。

#[path = "世界実行def/camera_system.rs"]
mod camera_system;
#[path = "世界実行def/contract.rs"]
pub(crate) mod contract;
#[path = "世界実行def/create.rs"]
mod create;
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
#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "世界実行def/写し取る場面def.rs"]
mod 写し取る場面def;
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
#[cfg(test)]
#[path = "世界実行def/呼ばれた処理def.rs"]
mod 呼ばれた処理def;
#[path = "世界実行def/問い合わせ件数の分布def.rs"]
mod 問い合わせ件数の分布def;
#[path = "世界実行def/問い合わせ件数別の刻みの所要時間.rs"]
mod 問い合わせ件数別の刻みの所要時間;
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
#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "世界実行def/振る舞いの写し取りtest準備.rs"]
mod 振る舞いの写し取りtest準備;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "世界実行def/振る舞いの写し取りのハッシュdef.rs"]
mod 振る舞いの写し取りのハッシュdef;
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
#[cfg(test)]
#[path = "世界実行def/順序の試験のゲームdef.rs"]
mod 順序の試験のゲームdef;

pub(crate) use game::{キツネの場所巡り, 歩くだけ};
pub(crate) use 世界実行の入口def::世界実行の入口;
pub(crate) use 刻みの秒数::ゲーム更新の刻みの長さ;
pub(crate) use 遊ばない起動の世界実行def::遊ばない起動の世界実行;

use blitz_engine::高さ場::高さ場の読み口;

use カメラの配線::プレイヤーカメラの配線;
use ゲームの規則def::{ゲームの規則, 固定刻みの物理, 物理への要求List};
use ゲーム状態の台帳def::ゲーム状態の台帳;
use 観測の記録::移動の観測の記録;

use crate::input::ゲーム操作の適用の方式;

/// `ゲーム`は回すゲームであり、ゲーム固有の状態と1つの処理の中の順序だけを持つ。
/// `操作の適用の方式`は実ウィンドウから届く操作をフレーム数の決まった実行で遮断する方式であり、ゲームの種類によらない。
/// `台帳`は動く個体の描画先と供給値、`高さ場の読み口`は世界の高さ、`カメラ`はプレイヤーカメラの系統と遮蔽の復帰、
/// `移動の記録`は刻みの観測の累計、`物理への要求`は物理の前の処理が刻みごとに書く器、`物理`は物理の処理であり、どれもゲームの種類によらない。
pub(crate) struct 世界実行<G: ゲームの規則> {
    ゲーム: G,
    操作の適用の方式: ゲーム操作の適用の方式,
    台帳: ゲーム状態の台帳,
    高さ場の読み口: 高さ場の読み口,
    カメラ: プレイヤーカメラの配線,
    移動の記録: 移動の観測の記録,
    物理への要求: 物理への要求List,
    物理: 固定刻みの物理,
}
