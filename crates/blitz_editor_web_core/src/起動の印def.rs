//! @explain @purpose @contract @see エディターが起動のたびに1回作り、ブラウザが基準に含めて送り返す値。開いている編集ファイルの識別子と版は起動ごとに数え直すため、前の起動の基準をこの印で拒む。
//!
//! 秘密の値ではなく、前の起動と区別できればよい。新しい依存を足さずに、起動の時刻とプロセスの番号を、プロセスごとに乱数で種を決める標準ライブラリのハッシュに通して作る。
//! 時刻と乱数を読むのは `from今の時刻と乱数の種` の1か所だけである。製品で呼ぶのは、要求の受け手を作る入口(`道具の通信の変換の登録簿::into要求の受け手と開いているファイルの管理`。コンポジションルート(層6)が起動のときに1回だけ呼ぶ)の中の、受け手の構築だけである。ゲートウェイは受け手が持つ印を読んで使い、ゲートウェイを起動し直しても印は作り直さない。
//! 通信では16進の文字列で書く。ブラウザは中身を読まず、等しいかだけを比べる。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断2」。

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash, Hasher};
use std::time::SystemTime;

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// @explain 起動の印とは、エディターが起動のたびに新しく作り、ブラウザが送る基準に含める値のことである。前の起動の基準を拒むために使う。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(transparent)]
pub struct 起動の印(String);

impl M不変Data for 起動の印 {}
impl MValueObject for 起動の印 {}

impl 起動の印 {
    /// @explain 今の時刻とプロセスの番号を、乱数で種を決めたハッシュに通して、この起動の印を作る。同じプロセスの中で2回呼んでも、ハッシュの種が変わるため別の印になる。
    pub fn from今の時刻と乱数の種() -> Self {
        let mut ハッシュ = RandomState::new().build_hasher();
        SystemTime::now().hash(&mut ハッシュ);
        std::process::id().hash(&mut ハッシュ);
        Self(format!("{:016x}", ハッシュ.finish()))
    }
}
