//! @explain @contract @purpose @external @see プロジェクトの検査を、WebSocket の接続を除く全部の要求に当てる axum の層。別のプロジェクトのエディター宛ての要求を、取得も書き込みもせずに 421 で断る。
//! ブラウザは、つながったプロジェクトを知った後の HTTP の要求に、見出し `Blitz-Project-Id`(32桁の16進)を付ける。ポートを持つ者に要求が届く所で取り違えを止めるため、守りの本体はブラウザでなくここに置く。
//! 見出しが無い要求(ページを読み込んだ直後)と、WebSocket の `/api/変更の通知` は通す。WebSocket は、ブラウザが見出しを付けられず、つながった先を「接続した」で知らせるためである。
//! 参照: `_doc/設計/起動と複数プロジェクトの実装の設計.md`「判断4」。

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use blitz_editor_web_core::接続先のプロジェクト;

use crate::プロジェクトの確認error::プロジェクトの確認Error;
use crate::変更の通知の入口::変更の通知の経路;

/// @explain @contract ブラウザがつながったプロジェクトの識別子を、HTTP の要求に付ける見出しの名前。ブラウザの側の同じ名前との一致は、設計書が約束する。
pub(crate) const プロジェクトの見出し: &str = "Blitz-Project-Id";

/// @explain @contract 要求の見出しが、このゲートウェイのプロジェクトの識別子と違えば 421 で断り、見出しが無いか同じなら次の処理へ渡す。
pub(crate) async fn プロジェクトを検査する(State(プロジェクト): State<Arc<接続先のプロジェクト>>, 要求: Request, 次: Next) -> Response {
    if 要求.uri().path() == 変更の通知の経路 {
        return 次.run(要求).await;
    }
    match 見出しを検査する(要求.headers(), &プロジェクト) {
        Ok(()) => 次.run(要求).await,
        Err(理由) => (理由.状態の番号(), format!("接続を断った: {理由}")).into_response(),
    }
}

// @contract 見出しが無ければ通す。1つだけあって文字として読め、識別子が同じなら通す。
fn 見出しを検査する(見出し一覧: &HeaderMap, プロジェクト: &接続先のプロジェクト) -> Result<(), プロジェクトの確認Error> {
    let mut 見出し = 見出し一覧.get_all(プロジェクトの見出し).iter();
    let Some(値) = 見出し.next() else {
        return Ok(());
    };
    if 見出し.next().is_some() {
        return Err(プロジェクトの確認Error::見出しを読めない);
    }
    let 要求の識別子 = 値.to_str().map_err(|_| プロジェクトの確認Error::見出しを読めない)?;
    if 要求の識別子 == プロジェクト.識別子の表記() {
        return Ok(());
    }
    Err(プロジェクトの確認Error::別のプロジェクトのエディター {
        要求の識別子: 要求の識別子.to_owned(),
        このエディターの識別子: プロジェクト.識別子の表記().to_owned(),
    })
}
