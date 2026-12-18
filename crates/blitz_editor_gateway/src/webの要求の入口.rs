//! @explain @contract @external @see HTTP の入口。どの入口も、経路と本文を Web の要求へ読み、イベントループへ届けて返事を待ち、返事を JSON で返す。道具を知らず、本文の素データは中身を見ずに運ぶ。
//! 失敗は `入口の処理Error` が状態の番号へ変換する。本文は JSON の値として読み、読めなければ 422 である(Content-Type は問わない)。
//! 入口の署名(状態と本文を受け、答えを返す非同期の関数)は axum が決める。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「基準と入口」の入口の一覧。

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use blitz_editor_web_core::{Webの要求, Webの返事, 開いている編集ファイルの識別子の番号};

use crate::ゲートウェイの状態def::ゲートウェイの状態;
use crate::入口の処理error::入口の処理Error;

pub(crate) type 入口の応答 = Result<Json<Webの返事>, 入口の処理Error>;

/// @explain GET `/api/プロジェクトの中身`。
pub(crate) async fn プロジェクトの中身を読む(State(状態): State<ゲートウェイの状態>) -> 入口の応答 {
    状態.try_届けて返事を待つ(Webの要求::プロジェクトの中身を読む).await.map(Json)
}

/// @explain POST `/api/開く`。本文は道具と保存先の指定である。
pub(crate) async fn 開く(State(状態): State<ゲートウェイの状態>, 本文: Bytes) -> 入口の応答 {
    let 指定 = serde_json::from_slice(&本文).map_err(入口の処理Error::本文を読めない)?;
    状態.try_届けて返事を待つ(Webの要求::開く(指定)).await.map(Json)
}

/// @explain POST `/api/新しく作る`。本文は道具と保存先の指定である。
pub(crate) async fn 新しく作る(State(状態): State<ゲートウェイの状態>, 本文: Bytes) -> 入口の応答 {
    let 指定 = serde_json::from_slice(&本文).map_err(入口の処理Error::本文を読めない)?;
    状態.try_届けて返事を待つ(Webの要求::新しく作る(指定)).await.map(Json)
}

/// @explain GET `/api/編集ファイルの一覧`。
pub(crate) async fn 編集ファイルを一覧する(State(状態): State<ゲートウェイの状態>) -> 入口の応答 {
    状態.try_届けて返事を待つ(Webの要求::編集ファイルを一覧する).await.map(Json)
}

/// @explain @contract GET `/api/編集ファイル/{識別子}`。番号として読めない識別子の編集ファイルは無いとして 404 を返す。
pub(crate) async fn 編集ファイルを取得する(State(状態): State<ゲートウェイの状態>, Path(識別子の表記): Path<String>) -> 入口の応答 {
    let 番号 = 識別子の表記.parse::<u64>().map_err(|_| 入口の処理Error::識別子を読めない(識別子の表記.clone()))?;
    let 識別子 = 開いている編集ファイルの識別子の番号::from番号(番号);
    状態.try_届けて返事を待つ(Webの要求::編集ファイルを取得する(識別子)).await.map(Json)
}

/// @explain POST `/api/編集ファイル/{識別子}/表示`。本文は道具ごとの表示の指定である。
pub(crate) async fn 指定した表示を取得する(State(状態): State<ゲートウェイの状態>, Path(識別子の表記): Path<String>, 本文: Bytes) -> 入口の応答 {
    let 番号 = 識別子の表記.parse::<u64>().map_err(|_| 入口の処理Error::識別子を読めない(識別子の表記))?;
    let 識別子 = 開いている編集ファイルの識別子の番号::from番号(番号);
    let 指定 = serde_json::from_slice(&本文).map_err(入口の処理Error::本文を読めない)?;
    状態.try_届けて返事を待つ(Webの要求::指定した表示を取得する(識別子, 指定)).await.map(Json)
}

/// @explain POST `/api/コマンド`。本文は基準とコマンドの素データの列である。
pub(crate) async fn コマンドを送信する(State(状態): State<ゲートウェイの状態>, 本文: Bytes) -> 入口の応答 {
    let 要求 = serde_json::from_slice(&本文).map_err(入口の処理Error::本文を読めない)?;
    状態.try_届けて返事を待つ(Webの要求::コマンドを送信する(要求)).await.map(Json)
}

/// @explain POST `/api/取り消す`。本文は基準である。
pub(crate) async fn 取り消す(State(状態): State<ゲートウェイの状態>, 本文: Bytes) -> 入口の応答 {
    let 基準 = serde_json::from_slice(&本文).map_err(入口の処理Error::本文を読めない)?;
    状態.try_届けて返事を待つ(Webの要求::取り消す(基準)).await.map(Json)
}

/// @explain POST `/api/やり直す`。本文は基準である。
pub(crate) async fn やり直す(State(状態): State<ゲートウェイの状態>, 本文: Bytes) -> 入口の応答 {
    let 基準 = serde_json::from_slice(&本文).map_err(入口の処理Error::本文を読めない)?;
    状態.try_届けて返事を待つ(Webの要求::やり直す(基準)).await.map(Json)
}

/// @explain @contract POST `/api/保存する`。本文は基準に、保存先が外で書き換えられていたときの扱いを足したものである。扱いの欄が無い本文(基準だけの本文)は、書かずに断る扱いとして読む。
pub(crate) async fn 保存する(State(状態): State<ゲートウェイの状態>, 本文: Bytes) -> 入口の応答 {
    let 要求 = serde_json::from_slice(&本文).map_err(入口の処理Error::本文を読めない)?;
    状態.try_届けて返事を待つ(Webの要求::保存する(要求)).await.map(Json)
}

/// @explain POST `/api/読み直す`。本文は基準である。
pub(crate) async fn 読み直す(State(状態): State<ゲートウェイの状態>, 本文: Bytes) -> 入口の応答 {
    let 基準 = serde_json::from_slice(&本文).map_err(入口の処理Error::本文を読めない)?;
    状態.try_届けて返事を待つ(Webの要求::読み直す(基準)).await.map(Json)
}

/// @explain POST `/api/閉じる`。本文は閉じる要求である。
pub(crate) async fn 閉じる(State(状態): State<ゲートウェイの状態>, 本文: Bytes) -> 入口の応答 {
    let 要求 = serde_json::from_slice(&本文).map_err(入口の処理Error::本文を読めない)?;
    状態.try_届けて返事を待つ(Webの要求::閉じる(要求)).await.map(Json)
}

/// @explain POST `/api/名前を付けて保存する`。本文は名前を付けて保存する要求である。
pub(crate) async fn 名前を付けて保存する(State(状態): State<ゲートウェイの状態>, 本文: Bytes) -> 入口の応答 {
    let 要求 = serde_json::from_slice(&本文).map_err(入口の処理Error::本文を読めない)?;
    状態.try_届けて返事を待つ(Webの要求::名前を付けて保存する(要求)).await.map(Json)
}
