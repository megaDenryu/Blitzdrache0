//! @explain 控えをロックする。描画をまたぐ控えの `Mutex` を借りる工程。受け取るのは `Mutex`、返すのはロックした控え。枠の描き手と部品の描き手が共に使う。

use std::sync::{Mutex, MutexGuard, PoisonError};

/// @explain @contract 控えをロックする。ほかの描画でパニックが起きてロックが破損状態(`PoisonError`)になっても、中身をそのまま使って描き続ける(パニックの後に描画を止めない)。
pub(super) fn 控えをロックする<T>(控え: &Mutex<T>) -> MutexGuard<'_, T> {
    控え.lock().unwrap_or_else(PoisonError::into_inner)
}
