//! 世界実行の契約: `アプリ`と`世界実行`の両側が読む値の型を1つの面として置く。
//! 配線の型(各ゲームの配線・`ゲーム状態の台帳`)と`ゲームの規則`の署名に出る境目の型はここに現れず、`アプリ`からは呼べない。
//! `アプリ`がこの面のほかに名前で使えるのは、`世界実行def`が再公開したトレイト`ゲームの規則`とゲームの型だけである。
//! 参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「判断12」の「値の型は共有し、配線の型は閉じる」。
//!
//! 固定刻みの入口が受け渡す`刻み入力`と`刻み結果`、描画機会の抽出の入口が作る`描画供給`はこの面が定義する。
//! 計器・要約・世界の形を尋ねる口の実装エラー・読込済みチャンクの形の出どころは、それらを作る型と同じ場所で定義されており、
//! この面はその定義をそのまま見せる。

#[path = "contract/カメラの入力.rs"]
mod カメラの入力;
#[path = "contract/ゲーム用高さ場def.rs"]
mod ゲーム用高さ場def;
#[path = "contract/刻み入力def.rs"]
mod 刻み入力def;
#[path = "contract/刻み結果def.rs"]
mod 刻み結果def;
#[path = "contract/描画供給def.rs"]
mod 描画供給def;
#[path = "contract/表示距離.rs"]
mod 表示距離;

pub(crate) use カメラの入力::この描画のカメラの入力;
pub(crate) use ゲーム用高さ場def::ゲーム用高さ場;
pub(crate) use 刻み入力def::刻み入力;
pub(crate) use 刻み結果def::刻み結果;
pub(crate) use 描画供給def::描画供給;
pub(crate) use 表示距離::表示距離の指示;

pub(crate) use super::instrument::{カメラの計器, 直前の刻みの移動, 直前の描画のカメラ, 移動とカメラの計器, 移動の計器};
pub(crate) use super::shape_version_record::刻みが見た世界の形の版の要約;
pub(crate) use super::summary::ゲーム進行の要約;
pub(crate) use super::世界の形のポート::{世界の形を尋ねる口の実装Error, 読込済みチャンクの形の出どころ};
pub(crate) use super::刻みの所要時間の分布def::刻みの所要時間の要約;
pub(crate) use super::問い合わせ件数の分布def::問い合わせ件数の要約;
pub(crate) use super::問い合わせ件数別の刻みの所要時間::件数別の刻みの所要時間の要約;
