//! @explain 違う区画を下地へ送るResult: 登録済みの下地が、前に送った区画と違う区画を下地のテクスチャへ送ろうとした結果の区別。
//! 同じ寸法なら違う区画だけを送り、送り残しの有無を再描画の要求で答える。寸法が違えば何も送らず、呼び手が下地を全体で作り直す。

use blitz_design::{MResult, MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::再描画の要求;

/// @explain 違う区画を下地へ送るResultとは、登録済みの下地が違う区画を送った結果が、同じ寸法の画像の違う区画を送った(送り残しがあれば直ちに再描画を求める)か、寸法が違うので送れなかった(全体を作り直す)かの区別のことである。
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum 違う区画を下地へ送るResult {
    送った(再描画の要求),       // 送り残しが無ければ要求なし。残っていれば直ちに
    寸法が違うので送れなかった, // 前に送った区画と寸法が違う。呼び手が全体で登録し直す
}

impl M不変Data for 違う区画を下地へ送るResult {}
impl MValueObject for 違う区画を下地へ送るResult {}
impl MResult for 違う区画を下地へ送るResult {}
