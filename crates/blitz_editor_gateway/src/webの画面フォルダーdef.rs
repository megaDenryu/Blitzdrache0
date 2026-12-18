//! @explain @purpose @contract @see Web の画面フォルダー。ブラウザのシェルとページのビルド結果を置くディレクトリを持ち、`/` に最初のページか案内のページを、`/api` の外の GET に画面フォルダーの中のファイルを返す。
//! 画面フォルダーは層6が実行ファイルのディレクトリから求めて渡す。ゲートウェイは実行ファイルのディレクトリもリポジトリも知らない。画面フォルダーもビルド結果も、無くてよい。
//! 画面フォルダーの外のファイルは配らない。配ってよいかは、ファイルを返す直前に毎回 `配ってよいファイル` が確認する。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「Web の画面フォルダーと配信」。

#[path = "webの画面フォルダーdef/案内のページ.rs"]
mod 案内のページ;
#[path = "webの画面フォルダーdef/配ってよいファイルdef.rs"]
mod 配ってよいファイルdef;

use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use blitz_file::絶対ディレクトリパス;

use 配ってよいファイルdef::配ってよいファイル;

// @contract ゲートウェイの入口が並ぶ経路の前置き。この下の経路は、入口に無くても画面フォルダーから探さない。
const 入口の経路の前置き: &str = "/api/";

blitz_file::パスの木! {
    /// @explain Web の画面フォルダーの中で、ゲートウェイが名指すもの。
    WEBの画面フォルダーのパス {
        /// @explain ブラウザが `/` で最初に開くページ。
        最初のページ: ファイル = "index.html",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Webの画面フォルダー {
    パス: WEBの画面フォルダーのパス,
}

impl Webの画面フォルダー {
    /// @explain @contract 画面フォルダーのディレクトリから作る。ディレクトリが無くても作れる(そのときは `/` に案内のページを返す)。
    pub fn new(画面フォルダー: 絶対ディレクトリパス) -> Self {
        Self {
            パス: WEBの画面フォルダーのパス::ルートから組み立てる(画面フォルダー),
        }
    }

    /// @explain `/` に最初のページを、`/api/` の外の経路に画面フォルダーの中のファイルを返すルーター。
    pub(crate) fn into画面のルーター(self: Arc<Self>) -> Router {
        Router::new().route("/", get(最初のページを返す)).fallback(画面フォルダーのファイルを返す).with_state(self)
    }

    // @explain @purpose 最初のページが画面フォルダーの中に在ればそれを、無ければ案内のページを返す。どちらもブラウザが毎回確認し直すようにする。ビルドし直した後に、古い最初のページが消えたファイルを指して白い画面になるのを防ぐためである。
    async fn 最初のページの応答(&self, 要求: Request) -> Response {
        let mut 応答 = match 配ってよいファイル::try_from画面フォルダーの中のファイル(self.パス.このディレクトリ(), self.パス.最初のページ()).await {
            Some(ファイル) => ファイル.into応答(要求).await,
            None => 案内のページ::案内のページの応答(self.パス.このディレクトリ()),
        };
        応答.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        応答
    }

    // @explain @contract GET と HEAD だけを受け、入口の経路の外で、経路が画面フォルダーの中に在るファイルを指せばそれを返す。ほかは 404 か 405 を返す。
    async fn 画面フォルダーのファイルの応答(&self, 要求: Request) -> Response {
        if 要求.method() != Method::GET && 要求.method() != Method::HEAD {
            return StatusCode::METHOD_NOT_ALLOWED.into_response();
        }
        if 要求.uri().path().starts_with(入口の経路の前置き) {
            return StatusCode::NOT_FOUND.into_response();
        }
        let ファイル = 配ってよいファイル::try_from経路(self.パス.このディレクトリ(), 要求.uri().path()).await;
        match ファイル {
            Some(ファイル) => ファイル.into応答(要求).await,
            None => StatusCode::NOT_FOUND.into_response(),
        }
    }
}

// @explain @external axum の入口。署名は axum が決め、中身は画面フォルダーのメソッドが持つ。
async fn 最初のページを返す(State(画面フォルダー): State<Arc<Webの画面フォルダー>>, 要求: Request) -> Response {
    画面フォルダー.最初のページの応答(要求).await
}

async fn 画面フォルダーのファイルを返す(State(画面フォルダー): State<Arc<Webの画面フォルダー>>, 要求: Request) -> Response {
    画面フォルダー.画面フォルダーのファイルの応答(要求).await
}
