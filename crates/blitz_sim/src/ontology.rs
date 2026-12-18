//! @contract @explain @see シミュレーションドメインの設計上の意味体系 (Issue #137)。
//!
//! 型が設計上何であるか(状態・規則など)は `blitz_design` の共通の設計解釈マーカーで言い、このモジュールは
//! シミュレーションだけが持つ語彙(時間尺度と、時間尺度に結び付いた状態)を足す。共通の設計解釈マーカーはここから再公開せず、利用側は `blitz_design` から直接 `use` する。
//!
//! 規則:
//! 1. `M` 接頭辞を持つトレイトはメソッドを持たない。
//! 2. `is-a` 関係のみ supertrait で表す。
//! 3. 1対1の関係は associated type で表す。
//! 4. 0..N / N..M の関係は generic な空トレイトで表す。

use blitz_design::MModelState;

/// @explain 設計上の役割: 時間尺度 (基本刻み、物理小刻み、拘束反復など)
pub trait M時間尺度 {}

/// @explain 時間局所状態: 特定の時間尺度の間だけ生存する状態
pub trait M時間局所状態: MModelState {
    type 生存範囲: M時間尺度;
}

// -----------------------------------------------------------------------------
// 時間尺度の語彙 (値を持たない型レベル概念)
// -----------------------------------------------------------------------------

/// @explain ゲーム全体の基本刻み (H = 1/60秒)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 基本刻み {}

/// @explain 基本刻みを n 分割した物理計算の1単位 (h = H / n)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 物理小刻み {}

/// @explain 1つの物理小刻み内で行われる拘束射影の反復
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 拘束反復 {}

impl M時間尺度 for 基本刻み {}
impl M時間尺度 for 物理小刻み {}
impl M時間尺度 for 拘束反復 {}
