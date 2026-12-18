//! @explain @coupled @external 自動露出の収束を待つ時間: 絵を変える出来事の後、待機型のイベントループが描き続ける時間。エンジンの自動露出の定数から導き、コピーした値を書かない。
//!
//! 長さは、自動補正段の上下限の幅(既定で下限-4EVから上限+6EVの10EV)を、補正段を下げる速さと上げる速さの遅い方(既定で毎秒1段)で割った秒数である。
//! 補正段は1秒にその速さまでしか動かないため、範囲の端から端まで動く最悪の場合でもこの時間で目標に届く。
//! 一次計測(`cargo xtask editor-smoke` が出す自動露出の行)で、実際に落ち着くまでの時間がこの長さに収まることを確認した。

use std::time::{Duration, Instant};

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::自動露出::{自動補正段の上下限, 露出の適応速度};

/// @explain 自動露出の収束を待つ時間とは、自動露出が範囲の端から端まで動くのにかかる時間のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 自動露出の収束を待つ時間 {
    長さ: Duration,
}

impl M不変Data for 自動露出の収束を待つ時間 {}
impl MValueObject for 自動露出の収束を待つ時間 {}

impl 自動露出の収束を待つ時間 {
    /// @coupled @purpose エンジンの自動補正段の上下限と露出の適応速度の既定値から導く。ゲームとエディターの見え方の層が、同じ既定値で自動露出の設定を作るためである。
    pub(crate) fn fromエンジンの既定() -> Self {
        Self::from上下限と適応速度(自動補正段の上下限::default(), 露出の適応速度::default())
    }

    /// @explain @purpose 自動補正段の上下限の幅を、補正段を下げる速さと上げる速さの遅い方で割った秒数にする。遅い方を使うのは、どちらの向きへ動く場合でもこの時間で目標に届くためである。
    pub(super) fn from上下限と適応速度(上下限: 自動補正段の上下限, 速度: 露出の適応速度) -> Self {
        let 幅 = 上下限.上限().値() - 上下限.下限().値();
        let 遅い方の速さ = 速度.補正段を下げる速さ().値().min(速度.補正段を上げる速さ().値());
        let 長さ = Duration::try_from_secs_f32(幅 / 遅い方の速さ).unwrap_or_else(|エラー| panic!("自動露出の範囲の幅と速さが有限で正という不変条件が破れ、収束の秒数を求められない: {エラー}"));
        Self { 長さ }
    }

    /// @explain @purpose 待つ長さが0の時間。期限は始めた時刻に過ぎる。自動露出の収束に依らない絵の期限に使う。
    pub(crate) fn zero() -> Self {
        Self { 長さ: Duration::ZERO }
    }

    pub(crate) fn 長さ(self) -> Duration {
        self.長さ
    }

    // @contract 今から数えて待ち終える時刻。待つ長さは十秒の桁であり、時刻に足して表せなくなる長さは不変条件の破れである。
    pub(crate) fn 今から数えた期限(self, 今: Instant) -> Instant {
        今.checked_add(self.長さ).unwrap_or_else(|| panic!("自動露出の収束を待つ時間{:?}を今の時刻に足せない", self.長さ))
    }
}
