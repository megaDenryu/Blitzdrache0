//! 前に出す頼みの待ち受けの足場テスト。同じプロセスの中で待ち受けを始め、頼みの宛先から頼んで、識別子が同じ頼みだけが届け先へ届くことと、読めない頼み・長すぎる頼み・黙った接続のあとも待ち受けが頼みを受けることを確かめる。マージの前に消す。

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use blitz_editor_core::プロジェクトの識別子;

use super::前に出す頼みの待ち受け;
use crate::前に出す頼みの通信::前に出す頼みの宛先def::前に出す頼みの宛先;
use crate::前に出す頼みの通信::前に出す頼みの送信errordef::前に出す頼みの送信Error;
use crate::前に出す頼みの届け先def::{前に出す頼みの届け先, 前に出す頼みの届け先が閉じたError};

// 届いた頼みの数を数えるだけの届け先。
struct 数えるだけの届け先 {
    届いた数: AtomicUsize,
}

impl 前に出す頼みの届け先 for 数えるだけの届け先 {
    fn try_頼みを届ける(&self) -> Result<(), 前に出す頼みの届け先が閉じたError> {
        self.届いた数.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

fn 待ち受けを始める(識別子: Option<プロジェクトの識別子>) -> Result<(前に出す頼みの待ち受け, Arc<数えるだけの届け先>), String> {
    let 届け先 = Arc::new(数えるだけの届け先 { 届いた数: AtomicUsize::new(0) });
    let 待ち受け = 前に出す頼みの待ち受け::try_始める(識別子, 届け先.clone()).map_err(|失敗| 失敗.to_string())?;
    Ok((待ち受け, 届け先))
}

fn 頼む(待ち受け: &前に出す頼みの待ち受け, 識別子: Option<プロジェクトの識別子>) -> Result<(), 前に出す頼みの送信Error> {
    前に出す頼みの宛先::fromポートと識別子(待ち受け.ポート(), 識別子).try_前に出すよう頼む()
}

fn 届いた数(届け先: &数えるだけの届け先) -> usize {
    届け先.届いた数.load(Ordering::SeqCst)
}

#[test]
fn 識別子が同じ頼みだけが届け先へ届き違う頼みは断られる() -> Result<(), String> {
    let 識別子 = プロジェクトの識別子::new();
    let (待ち受け, 届け先) = 待ち受けを始める(Some(識別子))?;
    頼む(&待ち受け, Some(識別子)).map_err(|失敗| 失敗.to_string())?;
    assert_eq!(届いた数(&届け先), 1);
    let 違う識別子の結果 = 頼む(&待ち受け, Some(プロジェクトの識別子::new()));
    assert!(matches!(違う識別子の結果, Err(前に出す頼みの送信Error::識別子が違う)), "違う識別子の頼みが断られなかった: {違う識別子の結果:?}");
    let 識別子の無い結果 = 頼む(&待ち受け, None);
    assert!(matches!(識別子の無い結果, Err(前に出す頼みの送信Error::識別子が違う)), "識別子の無い頼みが断られなかった: {識別子の無い結果:?}");
    assert_eq!(届いた数(&届け先), 1);
    Ok(())
}

#[test]
fn 識別子の無い待ち受けは識別子の無い頼みだけを受け付ける() -> Result<(), String> {
    let (待ち受け, 届け先) = 待ち受けを始める(None)?;
    頼む(&待ち受け, None).map_err(|失敗| 失敗.to_string())?;
    assert_eq!(届いた数(&届け先), 1);
    let 識別子ありの結果 = 頼む(&待ち受け, Some(プロジェクトの識別子::new()));
    assert!(matches!(識別子ありの結果, Err(前に出す頼みの送信Error::識別子が違う)), "識別子の有る頼みが断られなかった: {識別子ありの結果:?}");
    assert_eq!(届いた数(&届け先), 1);
    Ok(())
}

#[test]
fn 読めない頼みと長すぎる頼みと黙った接続のあとも待ち受けは頼みを受ける() -> Result<(), String> {
    let (待ち受け, 届け先) = 待ち受けを始める(None)?;
    let アドレス = (Ipv4Addr::LOCALHOST, 待ち受け.ポート().番号());
    let mut 壊れた接続 = TcpStream::connect(アドレス).map_err(|失敗| 失敗.to_string())?;
    壊れた接続.write_all(b"not json\n").map_err(|失敗| 失敗.to_string())?;
    壊れた接続.set_read_timeout(Some(Duration::from_secs(3))).map_err(|失敗| 失敗.to_string())?;
    let 壊れた頼みへの返事の長さ = 壊れた接続.read(&mut [0_u8; 16]).map_err(|失敗| 失敗.to_string())?;
    assert_eq!(壊れた頼みへの返事の長さ, 0, "読めない頼みに返事を返した");
    let mut 長い接続 = TcpStream::connect(アドレス).map_err(|失敗| 失敗.to_string())?;
    長い接続.write_all(&[b'a'; 2000]).map_err(|失敗| 失敗.to_string())?;
    let _黙った接続 = TcpStream::connect(アドレス).map_err(|失敗| 失敗.to_string())?;
    std::thread::sleep(Duration::from_millis(1500));
    頼む(&待ち受け, None).map_err(|失敗| 失敗.to_string())?;
    assert_eq!(届いた数(&届け先), 1);
    Ok(())
}
