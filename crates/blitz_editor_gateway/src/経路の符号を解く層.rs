//! @external @explain @contract @see 要求の経路のパーセント符号を、ルーターが経路を照合する前に解く axum の層。経路は日本語のまま登録できる。
//! axum は届いた生の経路で照合し、符号を解かない。ブラウザは日本語の経路を大文字の符号で送り、他の利用者は小文字の符号や符号化しない文字を送るため、照合の前に1か所で揃える。
//! 経路区切りの符号(`%2F`・`%5C`)は、解くと経路の構造が変わるため 400 で断る。問い合わせの部分は触らない。
//! 前例: `crates/editor_server/src/経路正規化アプリdef.rs`。

use axum::extract::Request;
use axum::http::{StatusCode, Uri, uri::PathAndQuery};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// @explain 要求の経路の符号を解いて次の処理へ渡す。解けない経路は 400 で断る。
pub(crate) async fn 経路の符号を解く(mut 要求: Request, 次: Next) -> Response {
    match try_符号を解いたuri(要求.uri()) {
        Ok(新しいuri) => {
            *要求.uri_mut() = 新しいuri;
            次.run(要求).await
        }
        Err(理由) => (StatusCode::BAD_REQUEST, format!("経路を読めない: {理由}")).into_response(),
    }
}

#[derive(Debug, thiserror::Error)]
enum 経路を解けない理由 {
    #[error("パーセント符号が壊れている")]
    符号が壊れている,
    #[error("符号化された経路区切りを含む")]
    符号化された経路区切りを含む,
    #[error("符号を解いた結果が UTF-8 でない")]
    UTF8でない,
    #[error("符号を解いた経路を組み立て直せない")]
    組み立て直せない,
}

fn try_符号を解いたuri(元: &Uri) -> Result<Uri, 経路を解けない理由> {
    let Some(経路と問い合わせ) = 元.path_and_query() else {
        return Ok(元.clone());
    };
    let 解いた経路 = try_経路を解く(経路と問い合わせ.path())?;
    let 新しい文 = match 経路と問い合わせ.query() {
        Some(問い合わせ) => format!("{解いた経路}?{問い合わせ}"),
        None => 解いた経路,
    };
    let 新しい経路と問い合わせ: PathAndQuery = 新しい文.parse().map_err(|_| 経路を解けない理由::組み立て直せない)?;
    let mut 部品 = 元.clone().into_parts();
    部品.path_and_query = Some(新しい経路と問い合わせ);
    Uri::from_parts(部品).map_err(|_| 経路を解けない理由::組み立て直せない)
}

fn try_経路を解く(経路: &str) -> Result<String, 経路を解けない理由> {
    let バイト列 = 経路.as_bytes();
    let mut 解いたバイト列 = Vec::with_capacity(バイト列.len());
    let mut 位置 = 0;
    while 位置 < バイト列.len() {
        if バイト列[位置] != b'%' {
            解いたバイト列.push(バイト列[位置]);
            位置 += 1;
            continue;
        }
        let 上位 = バイト列.get(位置 + 1).and_then(|桁| char::from(*桁).to_digit(16));
        let 下位 = バイト列.get(位置 + 2).and_then(|桁| char::from(*桁).to_digit(16));
        let (Some(上位), Some(下位)) = (上位, 下位) else {
            return Err(経路を解けない理由::符号が壊れている);
        };
        let 値 = u8::try_from(上位 * 16 + 下位).map_err(|_| 経路を解けない理由::符号が壊れている)?;
        if matches!(値, b'/' | b'\\') {
            return Err(経路を解けない理由::符号化された経路区切りを含む);
        }
        解いたバイト列.push(値);
        位置 += 3;
    }
    String::from_utf8(解いたバイト列).map_err(|_| 経路を解けない理由::UTF8でない)
}
