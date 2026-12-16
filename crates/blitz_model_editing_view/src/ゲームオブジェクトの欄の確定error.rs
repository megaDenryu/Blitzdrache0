//! ゲームオブジェクトの欄の確定Error: 欄に入れた値を、コアの値にできなかった理由。
//! 元の型を保ち、数値の範囲の外と、選択肢や名前の問題とを、画面に出す所で区別する。

use std::num::TryFromIntError;

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::{有限の実数の生成Error, 空でない文字列の生成Error};
use blitz_math::{クォータニオンの生成Error, 単位の量の生成Error, 単位変換Error, 軸ごとの倍率の生成Error};
use blitz_model_editing_core::利用者が付ける名前の生成Error;
use blitz_prefab_editing_core::ローカル変換の生成Error;

/// ゲームオブジェクトの欄の確定Errorとは、利用者が欄で確定した値を、コアの値にできない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub(crate) enum ゲームオブジェクトの欄の確定Error {
    /// 欄の記述と確定した値の変換は同じ欄から作るため、起きるのは配線の誤りである。
    #[error("受け取った値の種類が{期待する種類}の欄に合わない")]
    値の種類が合わない { 期待する種類: &'static str },
    #[error("名前が使えない: {0}")]
    名前が使えない(#[from] 利用者が付ける名前の生成Error),
    #[error("{0}")]
    数を変換できない(#[from] 単位変換Error),
    #[error("{0}")]
    単位の量を作れない(#[from] 単位の量の生成Error),
    #[error("{0}")]
    倍率を作れない(#[from] 軸ごとの倍率の生成Error),
    #[error("{0}")]
    回転を作れない(#[from] クォータニオンの生成Error),
    #[error("{0}")]
    置き方を作れない(#[from] ローカル変換の生成Error),
    #[error("{0}")]
    欄の数を作れない(#[from] 有限の実数の生成Error),
    #[error("{0}")]
    番号が大きすぎる(#[from] TryFromIntError),
    #[error("{0}")]
    選択肢の名前を作れない(#[from] 空でない文字列の生成Error),
}

impl M不変Data for ゲームオブジェクトの欄の確定Error {}
impl MValueObject for ゲームオブジェクトの欄の確定Error {}
