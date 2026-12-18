//! @purpose 待ち受け範囲。ゲートウェイがどの機器からの接続を受けるかと、配信の URL に書く IP アドレスの求め方を持つ。

use std::io;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 待ち受け範囲 {
    /// @explain このPCのブラウザだけが届く。`127.0.0.1` で待ち受ける。
    このPCだけ,
    /// @explain 同じネットワークの機器が届く。このPCの全部のネットワーク接続で待ち受ける。
    同じネットワーク,
}

impl 待ち受け範囲 {
    pub(crate) fn 待ち受けるアドレス(&self) -> IpAddr {
        match self {
            Self::このPCだけ => IpAddr::V4(Ipv4Addr::LOCALHOST),
            Self::同じネットワーク => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        }
    }

    /// @proof @contract 配信の URL に書く IP アドレス。「このPCだけ」は `127.0.0.1`、「同じネットワーク」は既定の経路の IP アドレスである。PC の名前は使わない。
    pub(crate) fn try_配信のアドレス(&self) -> io::Result<IpAddr> {
        match self {
            Self::このPCだけ => Ok(IpAddr::V4(Ipv4Addr::LOCALHOST)),
            Self::同じネットワーク => try_既定の経路のアドレス(),
        }
    }
}

// @external @explain 経路を決めるだけで、パケットは送らない。宛先はドキュメント用の予約アドレス(RFC 5737 の TEST-NET-1)であり、実在の機器ではない。
fn try_既定の経路のアドレス() -> io::Result<IpAddr> {
    let ソケット = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    ソケット.connect((Ipv4Addr::new(192, 0, 2, 1), 9))?;
    Ok(ソケット.local_addr()?.ip())
}
