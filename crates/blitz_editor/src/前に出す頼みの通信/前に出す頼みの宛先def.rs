//! 前に出す頼みの宛先と、宛先へ頼む側の工程。
//! 宛先は、エディターの連絡先(識別子あり)と、ランチャーの連絡先(識別子なし)のどちらからも作れる。そのため、頼む側は連絡先の型でなくこの宛先を受ける。
//! 注意: 前に出す頼みの届け先(`前に出す頼みの届け先`)は、頼みを受けたプロセスの中で、ウインドウを持つイベントループへ頼みを届ける先である。この宛先は、別のプロセスから頼みを送る先であり、別の概念である。

use std::io::Write;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::プロジェクトの識別子;
use blitz_editor_gateway::ポート番号;

use super::前に出す頼みの通信の形def::前に出す頼みの通信の形;
use super::前に出す返事の通信の形def::{前に出す返事の種類, 前に出す返事の通信の形};
use super::前に出すよう頼むerrordef::前に出すよう頼むError;
use super::行の読み取り;
use super::行の読み取りerrordef::行の読み取りError;
use super::通信の時間の上限;

/// 前に出す頼みの宛先とは、別のプロセスが前に出す頼みを送るために必要な、待ち受けているポートの番号と、頼む相手のプロジェクトの識別子(無いこともある)の組のことである。識別子が無い宛先は、識別子を持たないランチャーへの頼みを表す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 前に出す頼みの宛先 {
    ポート: ポート番号,
    識別子: Option<プロジェクトの識別子>,
}

impl M不変Data for 前に出す頼みの宛先 {}
impl MValueObject for 前に出す頼みの宛先 {}

impl 前に出す頼みの宛先 {
    pub(crate) fn fromポートと識別子(ポート: ポート番号, 識別子: Option<プロジェクトの識別子>) -> Self {
        Self { ポート, 識別子 }
    }

    /// 宛先のエディターかランチャーへ、前に出す頼みを送る。つなぐ・頼みを書く・返事を読むのそれぞれに通信の時間の上限を掛け、「前に出す」という返事が返ったときだけ成功とする。
    pub(crate) fn try_前に出すよう頼む(&self) -> Result<(), 前に出すよう頼むError> {
        let アドレス = SocketAddr::from((Ipv4Addr::LOCALHOST, self.ポート.番号()));
        let mut 接続 = TcpStream::connect_timeout(&アドレス, 通信の時間の上限).map_err(|失敗| 前に出すよう頼むError::つながらない { 説明: 失敗.to_string() })?;
        接続.set_write_timeout(Some(通信の時間の上限)).map_err(|失敗| 前に出すよう頼むError::つながらない { 説明: 失敗.to_string() })?;
        let 頼み = 前に出す頼みの通信の形::from識別子(self.識別子).try_to1行()?;
        接続.write_all(&頼み).map_err(|失敗| 前に出すよう頼むError::つながらない { 説明: 失敗.to_string() })?;
        match try_返事を読む(&mut 接続)? {
            前に出す返事の種類::前に出す => Ok(()),
            前に出す返事の種類::識別子が違う => Err(前に出すよう頼むError::識別子が違う),
        }
    }
}

// 返事の1行を、通信の時間の上限の内側で読み、返事の種類にする。時間切れだけを「返事が無い」に分け、そのほかの読めない理由は「返事を読めない」にまとめる。
fn try_返事を読む(接続: &mut TcpStream) -> Result<前に出す返事の種類, 前に出すよう頼むError> {
    let 行 = 行の読み取り::try_時間を限って行を読む(接続).map_err(|失敗| match 失敗 {
        行の読み取りError::時間切れ => 前に出すよう頼むError::返事が無い,
        行の読み取りError::接続が閉じられた | 行の読み取りError::行が長すぎる | 行の読み取りError::入出力の失敗 { .. } => 前に出すよう頼むError::返事を読めない { 説明: 失敗.to_string() },
    })?;
    前に出す返事の通信の形::try_from内容(&行)
        .map(|返事の形| 返事の形.返事())
        .map_err(|失敗| 前に出すよう頼むError::返事を読めない { 説明: 失敗.to_string() })
}
