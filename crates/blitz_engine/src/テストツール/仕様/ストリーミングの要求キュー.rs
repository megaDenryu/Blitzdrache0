//! @purpose @see 完了のキューを1件にすると、投入中の作業スレッドは完了の引き渡しで止まる。要求1件・作業1本なら9件全部を一度に投入できず、待ち時間の長さに依らず満杯を作れる。
//! 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_世界.md`「4.6 読み込みが追いつかないとき」
#![allow(clippy::unwrap_used)]
use crate::テストツール::ストリーミングのチャンク世界test準備::{世界を作る, 後始末する};
use crate::テストツール::ストリーミング調停の動かし方test準備::進める;
use crate::{ストリーミングメモリ量, ストリーミング調停, ストリーミング調停設定, チャンク座標, チャンク読込設定};
use std::time::{Duration, Instant};

#[test]
fn 要求キューが満杯なら以降を始めず次のフレームから必要な集合の順で再び読み込む() {
    let 座標一覧: Vec<_> = (-1..=1).flat_map(|東| (-1..=1).map(move |南| (東, 南))).collect();
    let (パス一覧, カタログ, 目録) = 世界を作る("d4b_queue_full", &座標一覧);
    let 設定 = ストリーミング調停設定 {
        先読み半径: 1,
        上限: ストリーミングメモリ量::new(u64::MAX, u64::MAX),
        読込: チャンク読込設定::try_new(1, 1, 1).unwrap(),
    };
    let mut 調停 = ストリーミング調停::try_起動する(設定, 目録).unwrap();
    let 期待 = [(0, 0), (-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)].map(|(東, 南)| チャンク座標::new(東, 南));
    let 初回 = 進める(&mut 調停, &カタログ, 50.0);
    assert!(!初回.読込開始list().is_empty());
    assert!(初回.読込開始list().len() < 期待.len(), "満杯の前提を作れなかった");
    let mut 始めた = 初回.読込開始list().to_vec();
    let 期限 = Instant::now() + Duration::from_secs(5);
    while 始めた.len() < 期待.len() {
        assert!(Instant::now() < 期限, "満杯で見送った要求を再び始めなかった");
        始めた.extend_from_slice(進める(&mut 調停, &カタログ, 50.0).読込開始list());
        std::thread::yield_now();
    }
    assert_eq!(始めた, 期待);
    drop(調停);
    後始末する(&パス一覧);
}
