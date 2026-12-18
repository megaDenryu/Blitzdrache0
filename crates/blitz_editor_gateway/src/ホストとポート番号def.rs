//! @explain ホストとポート番号。Host ヘッダーと、Origin のスキームより後ろの、ホストと番号の組。

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// @explain @contract ホストの種類とは、ホストとポート番号のホストが、IP アドレスか `localhost` かのことである。DNS の名前は持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ホストの種類 {
    IPアドレス(IpAddr),
    Localhost,
}

/// @explain @external ホストとポート番号とは、ホストと、あれば番号を書いた表記(`127.0.0.1:7903`・`[::1]:7903`・`localhost`)を読んだものである。IPv6 は角括弧で囲む。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ホストとポート番号 {
    ホスト: ホストの種類,
    番号: Option<u16>,
}

/// @explain ホストとポート番号を読めないErrorとは、ホストとポート番号を IP アドレスか localhost のホストと番号として読めない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ホストとポート番号を読めないError {
    形が違う,
    IPアドレスでもlocalhostでもない,
}

impl ホストとポート番号 {
    /// @explain Host ヘッダーの値を読む。
    pub(crate) fn try_parse(表記: &str) -> Result<Self, ホストとポート番号を読めないError> {
        let (ホストの表記, 角括弧付きか, 番号の表記) = 分ける(表記)?;
        let 番号 = 番号の表記.map(|文字| 文字.parse::<u16>().map_err(|_| ホストとポート番号を読めないError::形が違う)).transpose()?;
        let ホスト = if 角括弧付きか {
            ホストの種類::IPアドレス(IpAddr::V6(ホストの表記.parse::<Ipv6Addr>().map_err(|_| ホストとポート番号を読めないError::形が違う)?))
        } else if ホストの表記.eq_ignore_ascii_case("localhost") {
            ホストの種類::Localhost
        } else {
            let アドレス = ホストの表記.parse::<Ipv4Addr>().map_err(|_| ホストとポート番号を読めないError::IPアドレスでもlocalhostでもない)?;
            ホストの種類::IPアドレス(IpAddr::V4(アドレス))
        };
        Ok(Self { ホスト, 番号 })
    }

    /// @explain @contract Origin ヘッダーの値(`http://127.0.0.1:7903`)を読む。スキームは区別せず、パスを含む値は読めないとする。
    pub(crate) fn try_fromオリジン(表記: &str) -> Result<Self, ホストとポート番号を読めないError> {
        let (_, 権限) = 表記.split_once("://").ok_or(ホストとポート番号を読めないError::形が違う)?;
        if 権限.contains('/') {
            return Err(ホストとポート番号を読めないError::形が違う);
        }
        Self::try_parse(権限)
    }
}

// @explain @purpose ホストの表記と、角括弧で囲まれていたかと、番号の表記に分ける。囲まれていない IPv6 は番号と区別できないため読めないとする。
fn 分ける(表記: &str) -> Result<(&str, bool, Option<&str>), ホストとポート番号を読めないError> {
    if let Some(括弧より後) = 表記.strip_prefix('[') {
        let (中身, 残り) = 括弧より後.split_once(']').ok_or(ホストとポート番号を読めないError::形が違う)?;
        if 残り.is_empty() {
            return Ok((中身, true, None));
        }
        let 番号 = 残り.strip_prefix(':').ok_or(ホストとポート番号を読めないError::形が違う)?;
        return Ok((中身, true, Some(番号)));
    }
    match 表記.split_once(':') {
        None => Ok((表記, false, None)),
        Some((_, 番号)) if 番号.contains(':') => Err(ホストとポート番号を読めないError::形が違う),
        Some((ホスト, 番号)) => Ok((ホスト, false, Some(番号))),
    }
}
