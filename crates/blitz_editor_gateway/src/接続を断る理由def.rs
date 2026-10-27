//! 接続を断る理由。接続の検査が、要求を 403 で断るときに返す文になる。

/// 接続を断る理由とは、接続の検査が要求を断った理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum 接続を断る理由 {
    #[error("Host が無い")]
    Hostが無い,
    #[error("Host が複数あるか、文字として読めない")]
    Hostを読めない,
    #[error("Host「{0}」の形を読めない")]
    Hostの形を読めない(String),
    #[error("Host「{0}」は IP アドレスでも localhost でもない")]
    HostがIPアドレスでもlocalhostでもない(String),
    #[error("Origin が複数あるか、文字として読めないか、形を読めない")]
    Originを読めない,
    #[error("Origin が null である")]
    Originがnull,
    #[error("Origin「{origin}」のホストと番号が Host「{host}」と一致しない")]
    OriginがHostと一致しない { origin: String, host: String },
}
