//! @explain @contract @see 設定された本数のワーカーでファイル読込と形式検査を行う。1つのジョブは座標の地形と、あれば中身の2つのファイルを読む。要求順を保つのは1本の場合だけである。
//! 完了順に依存せず、座標とリセット世代で対応づけて反映する。`読込ジョブ`の`世代`は完了通知がそのまま持ち帰り、呼出し側が古い世代の完了を退ける根拠になる。
//! 参照: `streaming/coordinator/準備済みデータ.rs`

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::asset::実行時シーンのファイル;
use crate::streaming::チャンクの中身のファイルdef::チャンクの中身のファイル;
use crate::streaming::リセット世代def::リセット世代;
use crate::チャンク座標;

use super::{result::チャンク読込成果, チャンクのreadError, チャンク読込器, チャンク読込完了, 読んだチャンクの中身};
use crate::streaming::チャンク読込設定def::チャンク読込設定;

pub(super) struct 読込ジョブ {
    pub(super) チャンク: チャンク座標,
    pub(super) 地形: 実行時シーンのファイル,
    pub(super) 中身: Option<チャンクの中身のファイル>, // 目録の項目が中身を持たなければ無い
    pub(super) 世代: リセット世代,                    // 投入した時点のリセット世代
}

pub(super) fn try_起動する(設定: チャンク読込設定) -> Result<チャンク読込器, チャンクのreadError> {
    let (要求送信, 要求受信) = mpsc::sync_channel::<読込ジョブ>(設定.要求キュー容量());
    let (完了送信, 完了受信) = mpsc::sync_channel(設定.完了キュー容量());
    let 停止 = Arc::new(AtomicBool::new(false));
    let 共有要求受信 = Arc::new(Mutex::new(要求受信));
    let mut スレッド一覧 = Vec::with_capacity(設定.ワーカー本数());
    for 番号 in 0..設定.ワーカー本数() {
        スレッド一覧.push(try_ワーカーを起動する(番号, Arc::clone(&共有要求受信), 完了送信.clone(), Arc::clone(&停止))?);
    }
    Ok(チャンク読込器 {
        要求送信,
        完了受信: Some(完了受信),
        停止,
        スレッド一覧,
    })
}

fn try_ワーカーを起動する(
    番号: usize, 要求受信: Arc<Mutex<mpsc::Receiver<読込ジョブ>>>, 完了送信: mpsc::SyncSender<チャンク読込完了>, 停止: Arc<AtomicBool>
) -> Result<std::thread::JoinHandle<()>, チャンクのreadError> {
    std::thread::Builder::new()
        .name(format!("blitz-chunk-loader-{番号}"))
        .spawn(move || ワーカーを走らせる(&要求受信, &完了送信, &停止))
        .map_err(|エラー| チャンクのreadError::ワーカー起動失敗(エラー.to_string()))
}

fn ワーカーを走らせる(要求受信: &Mutex<mpsc::Receiver<読込ジョブ>>, 完了送信: &mpsc::SyncSender<チャンク読込完了>, 停止: &AtomicBool) {
    while !停止.load(Ordering::Acquire) {
        // @purpose mpscの受信側は共有できないため、ジョブを1件受け取るまでだけMutexを保持し、読込中は次のワーカーへ受信権を渡す。
        let Ok(受信) = 要求受信.lock() else { break };
        let 結果 = 受信.recv_timeout(Duration::from_millis(10));
        drop(受信);
        match 結果 {
            Ok(ジョブ) => {
                if 完了送信.send(読み込む(ジョブ)).is_err() {
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

/// @contract 地形を読めなかったときだけ完了を失敗にする。中身は地形を読めたときにだけ読み、読めなくても地形だけの成果にして事由を添える。
fn 読み込む(ジョブ: 読込ジョブ) -> チャンク読込完了 {
    let 開始 = Instant::now();
    let 結果 = ジョブ.地形.try_読み込んで読み込んだバイト数も返す().map(|(地形, 地形のバイト数)| {
        let (中身, 中身のバイト数) = 中身を読む(ジョブ.中身.as_ref());
        チャンク読込成果 {
            地形,
            中身,
            読込バイト数: 地形のバイト数 + 中身のバイト数,
            所要時間: 開始.elapsed(),
        }
    });
    チャンク読込完了::new(ジョブ.チャンク, ジョブ.世代, 結果)
}

/// @contract @external 返すバイト数は読めた中身のファイルの長さであり、読めなかった中身は0 とする。2つのファイルの長さはどちらも`isize::MAX`以下なので、和は`usize`を溢れない。
fn 中身を読む(ファイル: Option<&チャンクの中身のファイル>) -> (読んだチャンクの中身, usize) {
    let Some(ファイル) = ファイル else {
        return (読んだチャンクの中身::無し, 0);
    };
    match ファイル.try_読み込んで読み込んだバイト数も返す() {
        Ok((プレハブ, バイト数)) => (読んだチャンクの中身::読めた(プレハブ), バイト数),
        Err(事由) => (読んだチャンクの中身::読めなかった(事由), 0),
    }
}
