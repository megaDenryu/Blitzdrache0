//! @explain 接続元の申告。要求が申告した Host と Origin を集め、接続を通してよいかを検査する。

use axum::http::header::{HOST, ORIGIN};
use axum::http::{HeaderMap, Uri};

use crate::ホストとポート番号def::{ホストとポート番号, ホストとポート番号を読めないError};
use crate::接続を断る理由def::接続を断る理由;

#[derive(Debug, Clone, PartialEq, Eq)]
enum ヘッダーの申告 {
    無し,
    一つ(String),
    読めない,
}

impl ヘッダーの申告 {
    // @contract ヘッダーが複数ある、または文字として読めないときは読めないとする。
    fn fromヘッダー(ヘッダー一覧: &HeaderMap, 名前: &axum::http::HeaderName) -> Self {
        let mut 値の列 = ヘッダー一覧.get_all(名前).iter();
        match (値の列.next(), 値の列.next()) {
            (None, _) => Self::無し,
            (Some(値), None) => 値.to_str().map(|文字| Self::一つ(文字.to_string())).unwrap_or(Self::読めない),
            (Some(_), Some(_)) => Self::読めない,
        }
    }
}

/// @proof 接続元の申告とは、要求が申告した Host と Origin の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 接続元の申告 {
    host: ヘッダーの申告,
    origin: ヘッダーの申告,
}

impl 接続元の申告 {
    /// @external @explain 要求のヘッダーと URI から集める。HTTP/2 のように Host ヘッダーが無い要求は、URI の権限を Host とみなす。
    pub(crate) fn fromヘッダーとuri(ヘッダー一覧: &HeaderMap, uri: &Uri) -> Self {
        let host = match (ヘッダーの申告::fromヘッダー(ヘッダー一覧, &HOST), uri.authority()) {
            (ヘッダーの申告::無し, Some(権限)) => ヘッダーの申告::一つ(権限.as_str().to_string()),
            (申告, _) => 申告,
        };
        Self {
            host,
            origin: ヘッダーの申告::fromヘッダー(ヘッダー一覧, &ORIGIN),
        }
    }

    /// @contract Host が IP アドレスか localhost であり、Origin があれば Origin のホストと番号が Host と一致するときだけ通す。Origin が無ければ通す。
    pub(crate) fn try_検査する(&self) -> Result<(), 接続を断る理由> {
        let host表記 = match &self.host {
            ヘッダーの申告::一つ(表記) => 表記,
            ヘッダーの申告::無し => return Err(接続を断る理由::Hostが無い),
            ヘッダーの申告::読めない => return Err(接続を断る理由::Hostを読めない),
        };
        let host = ホストとポート番号::try_parse(host表記).map_err(|失敗| match 失敗 {
            ホストとポート番号を読めないError::形が違う => 接続を断る理由::Hostの形を読めない(host表記.clone()),
            ホストとポート番号を読めないError::IPアドレスでもlocalhostでもない => 接続を断る理由::HostがIPアドレスでもlocalhostでもない(host表記.clone()),
        })?;
        let origin表記 = match &self.origin {
            ヘッダーの申告::無し => return Ok(()),
            ヘッダーの申告::読めない => return Err(接続を断る理由::Originを読めない),
            ヘッダーの申告::一つ(表記) if 表記 == "null" => return Err(接続を断る理由::Originがnull),
            ヘッダーの申告::一つ(表記) => 表記,
        };
        let origin = ホストとポート番号::try_fromオリジン(origin表記).map_err(|_| 接続を断る理由::Originを読めない)?;
        if origin == host {
            return Ok(());
        }
        Err(接続を断る理由::OriginがHostと一致しない {
            origin: origin表記.clone(),
            host: host表記.clone(),
        })
    }
}
