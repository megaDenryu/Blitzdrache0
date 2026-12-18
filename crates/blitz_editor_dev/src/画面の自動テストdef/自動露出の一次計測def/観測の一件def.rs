//! @explain @purpose 観測の1件: 1回の描画の後に読んだ自動露出の観測の要点を、起動からの経過時間と並べて持つ値と、その観測で補正段が目標に落ち着いていたかの判定。
//!
//! 観測の生の単精度は、エンジンの露出補正段へ包んでから持つ。初期化前の観測の補正段は意味を持たず、GPUが有限でない値を返した観測は落ち着いたとみなせないため、追従中の値と選択肢で分ける。

use std::time::Duration;

use blitz_design::{M不変Data, M観測結果};
use blitz_engine::sky::露出補正段;
use blitz_render::自動露出::自動露出の観測;

/// @explain 補正段が目標に届いたとみなす差(EV。補正段と同じ2を底とする段数)。
const 落ち着いたとみなす差: f32 = 0.01;

// @explain 1回の観測で読んだ補正段の値。
#[derive(Debug, Clone, Copy, PartialEq)]
enum 観測した補正段 {
    初期化前,
    追従中 { 補正段: 露出補正段, 目標補正段: 露出補正段 },
    有限でない,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 観測の1件 {
    経過時間: Duration,
    補正段: 観測した補正段,
}

impl M不変Data for 観測の1件 {}
impl M観測結果 for 観測の1件 {}

impl 観測の1件 {
    pub(super) fn from観測(観測: &自動露出の観測, 経過時間: Duration) -> Self {
        Self {
            経過時間,
            補正段: 観測した補正段::from観測(観測),
        }
    }

    pub(super) fn 経過時間(&self) -> Duration {
        self.経過時間
    }

    /// @explain 初期化済みで、補正段と直近の目標補正段の差が許す差以内か。
    pub(super) fn 落ち着いているか(&self) -> bool {
        match self.補正段 {
            観測した補正段::追従中 { 補正段, 目標補正段 } => (補正段.値() - 目標補正段.値()).abs() <= 落ち着いたとみなす差,
            観測した補正段::初期化前 | 観測した補正段::有限でない => false,
        }
    }

    /// @explain 追従中の観測の補正段。初期化前と有限でない観測では無い。
    pub(super) fn 追従中の補正段(&self) -> Option<露出補正段> {
        match self.補正段 {
            観測した補正段::追従中 { 補正段, .. } => Some(補正段),
            観測した補正段::初期化前 | 観測した補正段::有限でない => None,
        }
    }
}

impl 観測した補正段 {
    fn from観測(観測: &自動露出の観測) -> Self {
        if !観測.初期化済み {
            return Self::初期化前;
        }
        match (露出補正段::try_new(観測.補正段), 露出補正段::try_new(観測.直近の目標補正段)) {
            (Ok(補正段), Ok(目標補正段)) => Self::追従中 { 補正段, 目標補正段 },
            (Err(_), _) | (_, Err(_)) => Self::有限でない,
        }
    }
}
