//! 接続から1行を読む工程。入力は接続、出力は改行を除いた1行のバイト列か、読めなかった理由である。
//! 読み取りの時間の上限は、読み取りの回数でなく1行を読み終えるまでの全体に掛ける。1バイトずつ遅く送り続ける相手に、上限の何倍も待たされないためである。

use std::io::{ErrorKind, Read};
use std::net::TcpStream;
use std::time::Instant;

use super::行の読み取りerrordef::行の読み取りError;
use super::{行の長さの上限, 通信の時間の上限};

/// 改行までの1行を、通信の時間の上限の内側で、行の長さの上限を超えない範囲で読む。改行より後ろに届いたバイトは捨てる。
pub(super) fn try_時間を限って行を読む(接続: &mut TcpStream) -> Result<Vec<u8>, 行の読み取りError> {
    let 期限 = Instant::now() + 通信の時間の上限;
    let mut 行 = Vec::new();
    let mut 読み取りの入れ物 = [0_u8; 128];
    loop {
        let 残り = 期限.saturating_duration_since(Instant::now());
        if 残り.is_zero() {
            return Err(行の読み取りError::時間切れ);
        }
        接続.set_read_timeout(Some(残り)).map_err(|失敗| 行の読み取りError::入出力の失敗 { 説明: 失敗.to_string() })?;
        match 接続.read(&mut 読み取りの入れ物) {
            Ok(0) => return Err(行の読み取りError::接続が閉じられた),
            Ok(読んだ長さ) => {
                let 読んだ分 = &読み取りの入れ物[..読んだ長さ];
                let 改行の位置 = 読んだ分.iter().position(|バイト| *バイト == b'\n');
                行.extend_from_slice(&読んだ分[..改行の位置.unwrap_or(読んだ分.len())]);
                if 行.len() > 行の長さの上限 {
                    return Err(行の読み取りError::行が長すぎる);
                }
                if 改行の位置.is_some() {
                    return Ok(行);
                }
            }
            Err(失敗) if matches!(失敗.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => return Err(行の読み取りError::時間切れ),
            Err(失敗) if 失敗.kind() == ErrorKind::Interrupted => {}
            Err(失敗) => return Err(行の読み取りError::入出力の失敗 { 説明: 失敗.to_string() }),
        }
    }
}
