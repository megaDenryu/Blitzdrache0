//! @explain @contract @purpose @external @rejected 配ってよいファイル: Web の画面フォルダーの中に在ると確認したファイル。要求の経路か、画面フォルダーの中に宣言したファイルから作り、tower-http の `ServeFile` で返す。
//! 経路の各要素は、ファイルかディレクトリの名前1つだけを認める。繋いだパスのリンクとジャンクションを解いた先が、同じく解いた画面フォルダーの下に無ければ認めない。画面フォルダーの中のリンクが外を指しても、外のファイルを配らないためである。
//! 呼び出し連鎖の中の独立した工程であり、受け取るものは画面フォルダーと経路(または宣言したファイル)、返すものは配ってよいファイル(配ってはならなければ無い)である。
//! 注意: 経路の符号は `経路の符号を解く層` が1回だけ解いてある。ここで解き直さない。解き直すと、二重に符号化した `%252e` が `..` に戻るためである。
//! 注意: 経路は要求ごとに決まり、パスの木で宣言できない。std のパスで画面フォルダーからのパスを組むのは、このファイルの中だけである。`ServeDir` を使わないのは、確認したパスと配るパスを同じものにするためである(`ServeDir` は経路を自分で解き直し、リンクも辿る)。

use std::path::{Component, Path, PathBuf};

use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};
use tower_http::services::ServeFile;

/// @explain 配ってよいファイルとは、リンクを解いた後も Web の画面フォルダーの下に在るファイルの、リンクを解いた絶対パスのことである。
pub(super) struct 配ってよいファイル(PathBuf);

impl 配ってよいファイル {
    /// @explain @contract 画面フォルダーの中に宣言したファイルが、リンクを解いても画面フォルダーの下に在れば作る。
    pub(super) async fn try_from画面フォルダーの中のファイル(画面フォルダー: &絶対ディレクトリパス, ファイル: &絶対ファイルパス) -> Option<Self> {
        Self::try_画面フォルダーの下なら(画面フォルダー, ファイル.外部の道具へ渡すパス().to_path_buf()).await
    }

    /// @explain @contract 符号を解いた経路の各要素を画面フォルダーへ繋いだファイルが、リンクを解いても画面フォルダーの下に在れば作る。名前1つでない要素を持つ経路では作らない。
    pub(super) async fn try_from経路(画面フォルダー: &絶対ディレクトリパス, 経路: &str) -> Option<Self> {
        let mut 候補 = 画面フォルダー.外部の道具へ渡すパス().to_path_buf();
        for 要素 in 経路.strip_prefix('/')?.split('/') {
            if !名前1つの要素か(要素) {
                return None;
            }
            候補.push(要素);
        }
        Self::try_画面フォルダーの下なら(画面フォルダー, 候補).await
    }

    /// @explain @external ファイルを返す。範囲の要求と更新の確認は `ServeFile` が扱う。読めなければ 500 を返す。
    pub(super) async fn into応答(self, 要求: Request) -> Response {
        match ServeFile::new(&self.0).try_call(要求).await {
            Ok(応答) => 応答.map(Body::new).into_response(),
            Err(理由) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Web の画面のファイルを読めない: {理由}")).into_response(),
        }
    }

    // @explain @contract 画面フォルダーと候補のリンクを解き、候補がファイルで画面フォルダーの下に在れば作る。どちらかが無ければ作らない。
    async fn try_画面フォルダーの下なら(画面フォルダー: &絶対ディレクトリパス, 候補: PathBuf) -> Option<Self> {
        let 解いた画面フォルダー = tokio::fs::canonicalize(画面フォルダー.外部の道具へ渡すパス()).await.ok()?;
        let 解いた候補 = tokio::fs::canonicalize(&候補).await.ok()?;
        let ファイルか = tokio::fs::metadata(&解いた候補).await.ok()?.is_file();
        (ファイルか && 解いた候補.starts_with(&解いた画面フォルダー)).then_some(Self(解いた候補))
    }
}

// @explain @contract @external 要素が、ファイルかディレクトリの名前1つだけか。空の要素・`.`・`..`・ドライブを名指す要素と、逆斜線(Windows の区切り)かコロン(Windows のドライブとファイルの別のデータの流れ)を含む要素を認めない。
fn 名前1つの要素か(要素: &str) -> bool {
    let mut 部品 = Path::new(要素).components();
    !要素.contains(['\\', ':']) && matches!((部品.next(), 部品.next()), (Some(Component::Normal(_)), None))
}
