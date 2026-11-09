//! Web の画面の置き場。ブラウザのシェルとページのビルド結果を置くディレクトリを持ち、`/` に最初のページか案内のページを、`/api` の外の GET に置き場の中のファイルを返す。
//! 置き場は層6が実行ファイルの置き場から求めて渡す。ゲートウェイは実行ファイルの置き場もリポジトリも知らない。置き場もビルド結果も、無くてよい。
//! 置き場の外のファイルは配らない。配ってよいかは、ファイルを返す直前に毎回 `配ってよいファイル` が確かめる。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「Web の画面の置き場と配信」。

#[path = "webの画面の置き場def/案内のページ.rs"]
mod 案内のページ;
#[path = "webの画面の置き場def/配ってよいファイルdef.rs"]
mod 配ってよいファイルdef;

use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use blitz_file::絶対ディレクトリパス;

use 配ってよいファイルdef::配ってよいファイル;

// ゲートウェイの入口が並ぶ経路の前置き。この下の経路は、入口に無くても置き場から探さない。
const 入口の経路の前置き: &str = "/api/";

blitz_file::パスの木! {
    /// Web の画面の置き場の中で、ゲートウェイが名指すもの。
    WEBの画面の置き場のパス {
        /// ブラウザが `/` で最初に開くページ。
        最初のページ: ファイル = "index.html",
    }
}

/// Webの画面の置き場とは、ブラウザのシェルとページのビルド結果を置くディレクトリのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Webの画面の置き場 {
    パス: WEBの画面の置き場のパス,
}

impl Webの画面の置き場 {
    /// 置き場のディレクトリから作る。ディレクトリが無くても作れる(そのときは `/` に案内のページを返す)。
    pub fn new(置き場: 絶対ディレクトリパス) -> Self {
        Self {
            パス: WEBの画面の置き場のパス::ルートから組み立てる(置き場),
        }
    }

    /// `/` に最初のページを、`/api/` の外の経路に置き場の中のファイルを返すルーター。
    pub(crate) fn into画面のルーター(self: Arc<Self>) -> Router {
        Router::new().route("/", get(最初のページを返す)).fallback(置き場のファイルを返す).with_state(self)
    }

    // 最初のページが置き場の中に在ればそれを、無ければ案内のページを返す。どちらもブラウザが毎回確かめ直すようにする。ビルドし直した後に、古い最初のページが消えたファイルを指して白い画面になるのを防ぐためである。
    async fn 最初のページの応答(&self, 要求: Request) -> Response {
        let mut 応答 = match 配ってよいファイル::try_from置き場の中のファイル(self.パス.このディレクトリ(), self.パス.最初のページ()).await {
            Some(ファイル) => ファイル.into応答(要求).await,
            None => 案内のページ::案内のページの応答(self.パス.このディレクトリ()),
        };
        応答.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        応答
    }

    // GET と HEAD だけを受け、入口の経路の外で、経路が置き場の中に在るファイルを指せばそれを返す。ほかは 404 か 405 を返す。
    async fn 置き場のファイルの応答(&self, 要求: Request) -> Response {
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

// axum の入口。署名は axum が決め、中身は置き場のメソッドが持つ。
async fn 最初のページを返す(State(置き場): State<Arc<Webの画面の置き場>>, 要求: Request) -> Response {
    置き場.最初のページの応答(要求).await
}

async fn 置き場のファイルを返す(State(置き場): State<Arc<Webの画面の置き場>>, 要求: Request) -> Response {
    置き場.置き場のファイルの応答(要求).await
}
